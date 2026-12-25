mod credentials;

use credentials::WindowsCredentialStore;
use serde::{Deserialize, Serialize};
use worklog_core::credentials::{
    run_synthetic_credential_roundtrip, UnavailableCredentialStore, DIAGNOSTIC_SERVICE_PREFIX,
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

pub fn run() -> tauri::Result<()> {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            bootstrap_info,
            diagnostic_ipc_probe,
            denied_privileged_probe,
            dev_credential_roundtrip_probe
        ])
        .run(tauri::generate_context!())
}

#[cfg(test)]
mod tests {
    use super::DiagnosticProbeRequest;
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
        assert!(validate_window_label("child-window", ALLOWED_MAIN_WINDOW).is_err());
    }
}
