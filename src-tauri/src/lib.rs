mod credentials;

use credentials::WindowsCredentialStore;
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::{Emitter, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use worklog_core::credentials::{
    run_synthetic_credential_roundtrip, UnavailableCredentialStore, DIAGNOSTIC_SERVICE_PREFIX,
};
use worklog_core::window_sync::{
    validate_sequence_window, DiagnosticSequenceState, SequenceSnapshot, CHILD_DIAGNOSTIC_WINDOW,
    DIAGNOSTIC_SEQUENCE_EVENT,
};
use worklog_core::{validate_probe_id, validate_window_label, ALLOWED_MAIN_WINDOW};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BootstrapInfo {
    schema_version: u32,
    kind: &'static str,
    app_version: &'static str,
    business_logic_runtime: &'static str,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct DiagnosticProbeRequest {
    probe_id: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DiagnosticProbeResponse {
    schema_version: u32,
    probe_id: String,
    window_label: String,
    boundary: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CredentialProbeResponse {
    schema_version: u32,
    target_scope: String,
    created: bool,
    read_matched: bool,
    replaced: bool,
    replaced_read_matched: bool,
    deleted: bool,
    confirmed_absent: bool,
    unavailable_store_error: String,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct SequenceSnapshotDto {
    schema_version: u32,
    sequence: u64,
    last_updated_by: String,
    child_open_count: u64,
    child_close_count: u64,
    child_is_open: bool,
}

impl From<SequenceSnapshot> for SequenceSnapshotDto {
    fn from(snap: SequenceSnapshot) -> Self {
        Self {
            schema_version: 1,
            sequence: snap.sequence,
            last_updated_by: snap.last_updated_by,
            child_open_count: snap.child_open_count,
            child_close_count: snap.child_close_count,
            child_is_open: snap.child_is_open,
        }
    }
}

/// Metadata only; this command makes no network, credential or storage calls.
#[tauri::command]
fn bootstrap_info(window: tauri::Window) -> Result<BootstrapInfo, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    Ok(BootstrapInfo {
        schema_version: 1,
        kind: worklog_core::STARTER_KIND,
        app_version: env!("CARGO_PKG_VERSION"),
        business_logic_runtime: worklog_core::BUSINESS_LOGIC_RUNTIME,
    })
}

/// Strict diagnostic command proving Rust-side payload validation and window checks.
#[tauri::command]
fn diagnostic_ipc_probe(
    window: tauri::Window,
    payload: DiagnosticProbeRequest,
) -> Result<DiagnosticProbeResponse, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    let probe_id = validate_probe_id(&payload.probe_id).map_err(str::to_owned)?;
    Ok(DiagnosticProbeResponse {
        schema_version: 1,
        probe_id,
        window_label: window.label().to_owned(),
        boundary: "rust-validated",
    })
}

/// Intentionally omitted from main window capabilities to prove Tauri ACL denial.
#[tauri::command]
fn denied_privileged_probe(_window: tauri::Window) -> Result<String, String> {
    Err("Command is not authorized for this window.".to_owned())
}

/// Pre-release developer diagnostic only (JWD-003); must be removed before JWD-049 release builds.
/// Exercises Windows Credential Manager with a temporary synthetic key and returns sanitized metadata only.
#[tauri::command]
fn dev_credential_roundtrip_probe(
    window: tauri::Window,
) -> Result<CredentialProbeResponse, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    let service = format!("{DIAGNOSTIC_SERVICE_PREFIX}desktop-probe");
    let report = run_synthetic_credential_roundtrip(
        &WindowsCredentialStore,
        &service,
        "synthetic-desktop-user",
    )
    .map_err(|err| err.to_string())?;

    let unavailable_store_error = match run_synthetic_credential_roundtrip(
        &UnavailableCredentialStore,
        &format!("{DIAGNOSTIC_SERVICE_PREFIX}locked-probe"),
        "synthetic-desktop-user",
    ) {
        Ok(_) => return Err("Unavailable credential store unexpectedly succeeded.".to_owned()),
        Err(err) => err.to_string(),
    };

    Ok(CredentialProbeResponse {
        schema_version: 1,
        target_scope: report.target_scope,
        created: report.created,
        read_matched: report.read_matched,
        replaced: report.replaced,
        replaced_read_matched: report.replaced_read_matched,
        deleted: report.deleted,
        confirmed_absent: report.confirmed_absent,
        unavailable_store_error,
    })
}

/// Reads the current Rust-owned diagnostic sequence snapshot (main and diagnostic-child).
#[tauri::command]
fn diagnostic_sequence_state(
    window: tauri::Window,
    state: tauri::State<'_, Mutex<DiagnosticSequenceState>>,
) -> Result<SequenceSnapshotDto, String> {
    validate_sequence_window(window.label()).map_err(str::to_owned)?;
    let guard = state
        .lock()
        .map_err(|_| "Diagnostic sequence state lock poisoned.".to_owned())?;
    Ok(SequenceSnapshotDto::from(guard.snapshot()))
}

/// Increments the Rust-owned diagnostic sequence and emits an event to all windows.
#[tauri::command]
fn diagnostic_sequence_increment(
    window: tauri::Window,
    app: tauri::AppHandle,
    state: tauri::State<'_, Mutex<DiagnosticSequenceState>>,
) -> Result<SequenceSnapshotDto, String> {
    validate_sequence_window(window.label()).map_err(str::to_owned)?;
    let dto = {
        let mut guard = state
            .lock()
            .map_err(|_| "Diagnostic sequence state lock poisoned.".to_owned())?;
        let snap = guard.increment(window.label()).map_err(str::to_owned)?;
        SequenceSnapshotDto::from(snap)
    };
    let _ = app.emit(DIAGNOSTIC_SEQUENCE_EVENT, dto.clone());
    Ok(dto)
}

/// Opens (or focuses) the secondary diagnostic child window (main window only).
/// Must be `async` on Windows so WebView2 creation does not deadlock the UI thread.
#[tauri::command]
async fn open_diagnostic_child_window(
    window: tauri::Window,
    app: tauri::AppHandle,
    state: tauri::State<'_, Mutex<DiagnosticSequenceState>>,
) -> Result<SequenceSnapshotDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    if let Some(existing) = app.get_webview_window(CHILD_DIAGNOSTIC_WINDOW) {
        let _ = existing.unminimize();
        let _ = existing.set_focus();
        let guard = state
            .lock()
            .map_err(|_| "Diagnostic sequence state lock poisoned.".to_owned())?;
        return Ok(SequenceSnapshotDto::from(guard.snapshot()));
    }

    let child = WebviewWindowBuilder::new(
        &app,
        CHILD_DIAGNOSTIC_WINDOW,
        WebviewUrl::App("index.html?view=child".into()),
    )
    .title("Worklog Studio - Diagnostic Child")
    .inner_size(560.0, 420.0)
    .min_inner_size(420.0, 320.0)
    .build()
    .map_err(|err| format!("Failed to open diagnostic child window: {err}"))?;

    let app_handle = app.clone();
    child.on_window_event(move |event| {
        if matches!(event, WindowEvent::Destroyed) {
            let state_ref = app_handle.state::<Mutex<DiagnosticSequenceState>>();
            let dto = {
                if let Ok(mut guard) = state_ref.lock() {
                    Some(SequenceSnapshotDto::from(guard.record_child_closed()))
                } else {
                    None
                }
            };
            if let Some(payload) = dto {
                let _ = app_handle.emit(DIAGNOSTIC_SEQUENCE_EVENT, payload);
            }
        }
    });

    let dto = {
        let mut guard = state
            .lock()
            .map_err(|_| "Diagnostic sequence state lock poisoned.".to_owned())?;
        SequenceSnapshotDto::from(guard.record_child_opened())
    };
    let _ = app.emit(DIAGNOSTIC_SEQUENCE_EVENT, dto.clone());
    Ok(dto)
}

/// Closes the secondary diagnostic child window if open (main window only).
#[tauri::command]
async fn close_diagnostic_child_window(
    window: tauri::Window,
    app: tauri::AppHandle,
) -> Result<bool, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    if let Some(existing) = app.get_webview_window(CHILD_DIAGNOSTIC_WINDOW) {
        existing
            .close()
            .map_err(|err| format!("Failed to close diagnostic child window: {err}"))?;
        Ok(true)
    } else {
        Ok(false)
    }
}

pub fn run() -> tauri::Result<()> {
    tauri::Builder::default()
        .manage(Mutex::new(DiagnosticSequenceState::default()))
        .invoke_handler(tauri::generate_handler![
            bootstrap_info,
            diagnostic_ipc_probe,
            denied_privileged_probe,
            dev_credential_roundtrip_probe,
            diagnostic_sequence_state,
            diagnostic_sequence_increment,
            open_diagnostic_child_window,
            close_diagnostic_child_window
        ])
        .run(tauri::generate_context!())
}

#[cfg(test)]
mod tests {
    use super::DiagnosticProbeRequest;
    use worklog_core::window_sync::{validate_sequence_window, CHILD_DIAGNOSTIC_WINDOW};
    use worklog_core::{validate_probe_id, validate_window_label, ALLOWED_MAIN_WINDOW};

    #[test]
    fn valid_request_passes_core_checks() {
        let req = DiagnosticProbeRequest {
            probe_id: "jwd-002-probe".to_owned(),
        };
        assert!(validate_window_label("main", ALLOWED_MAIN_WINDOW).is_ok());
        assert_eq!(
            validate_probe_id(&req.probe_id),
            Ok("jwd-002-probe".to_owned())
        );
    }

    #[test]
    fn unauthorized_window_is_denied() {
        assert!(validate_window_label(CHILD_DIAGNOSTIC_WINDOW, ALLOWED_MAIN_WINDOW).is_err());
        assert!(validate_sequence_window("unknown-window").is_err());
    }
}
