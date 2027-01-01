mod app_lock;
mod credentials;
mod jira_service;
pub mod jira_transport;
mod single_instance;
mod storage;

use app_lock::WindowsUserConsentVerifier;
use credentials::WindowsCredentialStore;
use jira_service::{
    JiraServiceState, PublishDraftOutcome, SplitExecutionOutcome, TransitionOutcome,
};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use storage::{AppStorage, BulkDraftInput, NextTimerTarget};
use tauri::menu::{MenuBuilder, MenuItemBuilder};
use tauri::tray::TrayIconBuilder;
use tauri::{Emitter, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use worklog_core::app_lock::{
    AppLockSnapshot, AppLockState, CommandAuthClass, OsVerifierPort, PROFILE_LOCKED_ERROR,
};
use worklog_core::credentials::{
    run_synthetic_credential_roundtrip, UnavailableCredentialStore, DIAGNOSTIC_SERVICE_PREFIX,
};
use worklog_core::instance::{
    InstanceOwnershipSnapshot, InstanceOwnershipState, INSTANCE_FOCUS_EVENT,
};
use worklog_core::issues::{IssueSortField, ASSIGNED_ISSUES_JQL};
use worklog_core::provider::{ExternalWorkItem, RemoteWorklogItem};
use worklog_core::publication::{
    compute_approval_hash, PendingOperationSummary, PublicationReceiptRecord, ReconciliationMatch,
};
use worklog_core::storage::StorageDiagnosticsSnapshot;
use worklog_core::summary::current_utc_iso;
use worklog_core::timer::{
    compute_elapsed_work_secs, format_elapsed_for_draft_input, format_safe_tray_status,
    validate_timer_window, ActiveTimerRecord, TimerState, FLOATING_TIMER_WINDOW,
    QUIT_REQUESTED_EVENT, TIMER_UPDATED_EVENT,
};
use worklog_core::window_sync::{
    validate_sequence_window, DiagnosticSequenceState, SequenceSnapshot, CHILD_DIAGNOSTIC_WINDOW,
    DIAGNOSTIC_SEQUENCE_EVENT,
};
use worklog_core::workspace::{
    compute_local_daily_summary, local_iso_in_zone, ConnectionRecord, LocalProjectRecord,
    LocalTaskRecord, LocalWorklogRecord, WorkspaceProfileRecord, JIRA_API_TOKEN_DISCLOSURE,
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

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct InstanceOwnershipDto {
    schema_version: u32,
    pid: u32,
    scope: String,
    is_primary: bool,
    duplicate_launch_count: u64,
    locked: bool,
    last_focus_preserved_lock: bool,
    main_window_visible: bool,
}

impl InstanceOwnershipDto {
    fn from_snapshot(snap: InstanceOwnershipSnapshot, main_window_visible: bool) -> Self {
        Self {
            schema_version: 1,
            pid: std::process::id(),
            scope: snap.scope,
            is_primary: snap.is_primary,
            duplicate_launch_count: snap.duplicate_launch_count,
            locked: snap.locked,
            last_focus_preserved_lock: snap.last_focus_preserved_lock,
            main_window_visible,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SetDiagnosticLockRequest {
    locked: bool,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct StorageDiagnosticsDto {
    schema_version: u32,
    initialized: bool,
    db_schema_version: i64,
    expected_schema_version: i64,
    migrations_applied: usize,
    foreign_keys_enabled: bool,
    journal_mode: String,
    table_count: usize,
    has_published_history_table: bool,
    recovery_guidance: Option<String>,
}

impl From<StorageDiagnosticsSnapshot> for StorageDiagnosticsDto {
    fn from(snap: StorageDiagnosticsSnapshot) -> Self {
        Self {
            schema_version: 1,
            initialized: snap.initialized,
            db_schema_version: snap.schema_version,
            expected_schema_version: snap.expected_schema_version,
            migrations_applied: snap.migrations_applied,
            foreign_keys_enabled: snap.foreign_keys_enabled,
            journal_mode: snap.journal_mode,
            table_count: snap.table_count,
            has_published_history_table: snap.has_published_history_table,
            recovery_guidance: snap.recovery_guidance,
        }
    }
}

/// Controls whether closing the main window hides to tray or exits explicitly (JWD-074).
struct QuitGuardState {
    allow_exit: AtomicBool,
}

impl Default for QuitGuardState {
    fn default() -> Self {
        Self {
            allow_exit: AtomicBool::new(false),
        }
    }
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ActiveTimerDto {
    schema_version: u32,
    session_id: String,
    profile_id: String,
    revision: i64,
    state: &'static str,
    started_at_epoch_secs: i64,
    started_at_utc: String,
    elapsed_work_secs: u64,
    suggested_duration_input: String,
    pause_count: usize,
    project_id: Option<String>,
    task_id: Option<String>,
    connection_id: Option<String>,
    target_issue_key: Option<String>,
    description: String,
}

impl ActiveTimerDto {
    fn from_record(r: ActiveTimerRecord) -> Self {
        let now_secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let elapsed = compute_elapsed_work_secs(&r, now_secs);
        Self {
            schema_version: 1,
            session_id: r.session_id,
            profile_id: r.profile_id,
            revision: r.revision,
            state: r.state.as_str(),
            started_at_epoch_secs: r.started_at_epoch_secs,
            started_at_utc: r.started_at_utc,
            elapsed_work_secs: elapsed,
            suggested_duration_input: format_elapsed_for_draft_input(elapsed),
            pause_count: r.pauses.len(),
            project_id: r.project_id,
            task_id: r.task_id,
            connection_id: r.connection_id,
            target_issue_key: r.target_issue_key,
            description: r.description,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ProfileScopedTimerRequest {
    profile_id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct StartTimerRequest {
    profile_id: String,
    #[serde(default)]
    project_id: Option<String>,
    #[serde(default)]
    task_id: Option<String>,
    #[serde(default)]
    connection_id: Option<String>,
    #[serde(default)]
    target_issue_key: Option<String>,
    #[serde(default)]
    description: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CancelTimerReviewRequest {
    profile_id: String,
    resume_running: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NextTimerTargetRequest {
    #[serde(default)]
    project_id: Option<String>,
    #[serde(default)]
    task_id: Option<String>,
    #[serde(default)]
    connection_id: Option<String>,
    #[serde(default)]
    target_issue_key: Option<String>,
    #[serde(default)]
    description: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SaveTimerDraftRequest {
    profile_id: String,
    expected_revision: i64,
    project_id: Option<String>,
    task_id: Option<String>,
    #[serde(default)]
    connection_id: Option<String>,
    #[serde(default)]
    target_issue_key: Option<String>,
    duration_input: String,
    start_local_iso: String,
    iana_zone: String,
    description: String,
    #[serde(default)]
    switch_next: Option<NextTimerTargetRequest>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct SaveTimerDraftResultDto {
    schema_version: u32,
    saved_worklog: LocalWorklogDto,
    next_timer: Option<ActiveTimerDto>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct DiscardTimerRequest {
    profile_id: String,
    expected_revision: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ConfirmQuitActionRequest {
    action: String,
    #[serde(default)]
    save_payload: Option<SaveTimerDraftRequest>,
    #[serde(default)]
    profile_id: Option<String>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct QuitCheckDto {
    schema_version: u32,
    outcome: &'static str,
    active_timer: Option<ActiveTimerDto>,
}

fn emit_timer_update(app: &tauri::AppHandle, timer: Option<&ActiveTimerDto>, locked: bool) {
    let _ = app.emit(TIMER_UPDATED_EVENT, timer.cloned());
    if let Some(tray) = app.tray_by_id("worklog-tray") {
        let state_enum = timer.and_then(|t| TimerState::parse(t.state).ok());
        let _ = tray.set_tooltip(Some(format_safe_tray_status(state_enum, locked)));
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct StageRemoteDeleteRequest {
    profile_id: String,
    connection_id: String,
    issue_key: String,
    remote_worklog_id: String,
    base_started_utc: String,
    base_duration_secs: u32,
    base_description: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct UndoStagedChangeRequest {
    profile_id: String,
    local_id: String,
    expected_revision: i64,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct DeletedUndoBufferDto {
    connection_id: String,
    item_key: String,
    original_remote_id: String,
    duration_secs: u32,
    started_utc: String,
    description: String,
    session_only_notice: &'static str,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct StageSplitRequest {
    profile_id: String,
    connection_id: String,
    issue_key: String,
    remote_worklog_id: String,
    base_started_utc: String,
    base_duration_secs: u32,
    base_description: String,
    part1_duration_input: String,
    part1_description: String,
    part2_duration_input: String,
    part2_description: String,
    start_local_iso: String,
    iana_zone: String,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct StageSplitResultDto {
    schema_version: u32,
    split_group_id: String,
    part1: LocalWorklogDto,
    part2: LocalWorklogDto,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ExecuteSplitGroupRequest {
    profile_id: String,
    connection_id: String,
    issue_key: String,
    part1_local_id: String,
    part1_expected_revision: i64,
    part1_approval_hash: String,
    part2_local_id: String,
    part2_expected_revision: i64,
    part2_approval_hash: String,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct SplitExecutionResultDto {
    schema_version: u32,
    outcome: &'static str,
    operation_id: String,
    original_remote_id: Option<String>,
    known_new_part_id: Option<String>,
    message: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ResolveConflictReviseRequest {
    profile_id: String,
    local_id: String,
    expected_revision: i64,
    remote_worklog_id: String,
    issue_key: String,
    latest_remote_started_utc: String,
    latest_remote_duration_secs: u32,
    latest_remote_description: String,
    duration_input: String,
    start_local_iso: String,
    iana_zone: String,
    description: String,
}

/// Manages initialized SQLite storage or a sanitized startup recovery error.
enum ManagedStorage {
    Ready(AppStorage),
    Failed(String),
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct WorkspaceProfileDto {
    schema_version: u32,
    profile_id: String,
    display_name: String,
    lock_enabled: bool,
    created_at_utc: String,
}

impl From<WorkspaceProfileRecord> for WorkspaceProfileDto {
    fn from(rec: WorkspaceProfileRecord) -> Self {
        Self {
            schema_version: 1,
            profile_id: rec.profile_id,
            display_name: rec.display_name,
            lock_enabled: rec.lock_enabled,
            created_at_utc: rec.created_at_utc,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CreateProfileRequest {
    display_name: String,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct LocalProjectDto {
    schema_version: u32,
    project_id: String,
    profile_id: String,
    name: String,
    archived: bool,
}

impl From<LocalProjectRecord> for LocalProjectDto {
    fn from(r: LocalProjectRecord) -> Self {
        Self {
            schema_version: 1,
            project_id: r.project_id,
            profile_id: r.profile_id,
            name: r.name,
            archived: r.archived,
        }
    }
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct LocalTaskDto {
    schema_version: u32,
    task_id: String,
    project_id: String,
    title: String,
    archived: bool,
}

impl From<LocalTaskRecord> for LocalTaskDto {
    fn from(r: LocalTaskRecord) -> Self {
        Self {
            schema_version: 1,
            task_id: r.task_id,
            project_id: r.project_id,
            title: r.title,
            archived: r.archived,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ListProjectsRequest {
    profile_id: String,
    include_archived: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CreateProjectRequest {
    profile_id: String,
    name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RenameProjectRequest {
    profile_id: String,
    project_id: String,
    name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ArchiveProjectRequest {
    profile_id: String,
    project_id: String,
    archived: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ListTasksRequest {
    profile_id: String,
    project_id: String,
    include_archived: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CreateTaskRequest {
    profile_id: String,
    project_id: String,
    title: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RenameTaskRequest {
    profile_id: String,
    task_id: String,
    title: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ArchiveTaskRequest {
    profile_id: String,
    task_id: String,
    archived: bool,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct LocalWorklogDto {
    schema_version: u32,
    local_id: String,
    profile_id: String,
    project_id: Option<String>,
    task_id: Option<String>,
    connection_id: Option<String>,
    target_issue_key: Option<String>,
    approval_hash: Option<String>,
    change_kind: Option<String>,
    split_group_id: Option<String>,
    revision: i64,
    duration_secs: u32,
    start_utc: String,
    start_local_iso: String,
    iana_zone: String,
    description: String,
    draft_state: &'static str,
}

impl From<LocalWorklogRecord> for LocalWorklogDto {
    fn from(r: LocalWorklogRecord) -> Self {
        let approval_hash = match (&r.connection_id, &r.target_issue_key) {
            (Some(cid), Some(key)) => Some(compute_approval_hash(
                &r.local_id,
                r.revision,
                cid,
                key,
                &r.start_utc,
                r.duration_secs,
                &r.description,
            )),
            _ => None,
        };
        Self {
            schema_version: 1,
            local_id: r.local_id,
            profile_id: r.profile_id,
            project_id: r.project_id,
            task_id: r.task_id,
            connection_id: r.connection_id,
            target_issue_key: r.target_issue_key,
            approval_hash,
            change_kind: None,
            split_group_id: None,
            revision: r.revision,
            duration_secs: r.duration_secs,
            start_local_iso: local_iso_in_zone(&r.start_utc, &r.iana_zone).unwrap_or_default(),
            start_utc: r.start_utc,
            iana_zone: r.iana_zone,
            description: r.description,
            draft_state: r.draft_state,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ListWorklogsRequest {
    profile_id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CreateWorklogRequest {
    profile_id: String,
    project_id: Option<String>,
    task_id: Option<String>,
    #[serde(default)]
    connection_id: Option<String>,
    #[serde(default)]
    target_issue_key: Option<String>,
    duration_input: String,
    start_local_iso: String,
    iana_zone: String,
    description: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct BindDraftDestinationRequest {
    profile_id: String,
    local_id: String,
    expected_revision: i64,
    connection_id: Option<String>,
    target_issue_key: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct UpdateWorklogRequest {
    profile_id: String,
    local_id: String,
    expected_revision: i64,
    project_id: Option<String>,
    task_id: Option<String>,
    duration_input: String,
    start_local_iso: String,
    iana_zone: String,
    description: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct DailySummaryRequest {
    profile_id: String,
    local_date: String,
    iana_zone: String,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct LocalDailySummaryDto {
    schema_version: u32,
    local_date: String,
    iana_zone: String,
    scope_label: &'static str,
    total_seconds: u64,
    total_matching_entries: usize,
    entries: Vec<LocalWorklogDto>,
}

fn with_ready_storage<T, F>(
    state: &tauri::State<'_, Mutex<ManagedStorage>>,
    op: F,
) -> Result<T, String>
where
    F: FnOnce(&AppStorage) -> Result<T, String>,
{
    let guard = state
        .lock()
        .map_err(|_| "Storage state lock poisoned.".to_owned())?;
    match &*guard {
        ManagedStorage::Ready(storage) => op(storage),
        ManagedStorage::Failed(guidance) => Err(guidance.clone()),
    }
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct AppLockStatusDto {
    schema_version: u32,
    enabled: bool,
    locked: bool,
    availability: &'static str,
    availability_detail: &'static str,
    live_db_disclosure: &'static str,
}

impl From<AppLockSnapshot> for AppLockStatusDto {
    fn from(s: AppLockSnapshot) -> Self {
        Self {
            schema_version: 1,
            enabled: s.enabled,
            locked: s.locked,
            availability: s.availability.as_str(),
            availability_detail: s.availability_detail,
            live_db_disclosure: s.live_db_disclosure,
        }
    }
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct JiraConnectionDto {
    schema_version: u32,
    connection_id: String,
    profile_id: String,
    provider_kind: String,
    resource_id: String,
    verified_user_id: String,
    safe_name: String,
    generation: i64,
}

impl From<ConnectionRecord> for JiraConnectionDto {
    fn from(r: ConnectionRecord) -> Self {
        Self {
            schema_version: 1,
            connection_id: r.connection_id,
            profile_id: r.profile_id,
            provider_kind: r.provider_kind,
            resource_id: r.resource_id,
            verified_user_id: r.verified_user_id,
            safe_name: r.safe_name,
            generation: r.generation,
        }
    }
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct JiraConnectionsListDto {
    schema_version: u32,
    auth_mode_disclosure: &'static str,
    connections: Vec<JiraConnectionDto>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ConnectJiraResultDto {
    schema_version: u32,
    connection: JiraConnectionDto,
    updated_existing: bool,
    verified_display_name: String,
    auth_mode_disclosure: &'static str,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct TestJiraConnectionDto {
    schema_version: u32,
    ok: bool,
    verified_account_id: String,
    verified_display_name: String,
    site_url: String,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ExternalIssueDto {
    schema_version: u32,
    connection_id: String,
    item_key: String,
    summary: String,
    status_name: String,
    priority_name: Option<String>,
    due_date: Option<String>,
    updated_at: Option<String>,
    assignee_name: Option<String>,
    original_estimate_secs: Option<u64>,
    remaining_estimate_secs: Option<u64>,
    time_spent_secs: Option<u64>,
    browse_url: Option<String>,
}

impl From<ExternalWorkItem> for ExternalIssueDto {
    fn from(i: ExternalWorkItem) -> Self {
        Self {
            schema_version: 1,
            connection_id: i.connection_id,
            item_key: i.item_key,
            summary: i.summary,
            status_name: i.status_name,
            priority_name: i.priority_name,
            due_date: i.due_date,
            updated_at: i.updated_at,
            assignee_name: i.assignee_name,
            original_estimate_secs: i.original_estimate_secs,
            remaining_estimate_secs: i.remaining_estimate_secs,
            time_spent_secs: i.time_spent_secs,
            browse_url: i.browse_url,
        }
    }
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct AssignedIssuesListDto {
    schema_version: u32,
    connection_id: String,
    jql: &'static str,
    complete: bool,
    assigned_count: usize,
    items: Vec<ExternalIssueDto>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ListConnectionsRequest {
    profile_id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ConnectJiraRequest {
    profile_id: String,
    site_url: String,
    email: String,
    api_token: String,
    safe_name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ConnectionScopedRequest {
    profile_id: String,
    connection_id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct BrowseAssignedIssuesRequest {
    profile_id: String,
    connection_id: String,
    sort_by: String,
    filter_text: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct FindIssueByKeyRequest {
    profile_id: String,
    connection_id: String,
    issue_key: String,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct RemoteWorklogDto {
    schema_version: u32,
    remote_worklog_id: String,
    item_key: String,
    author_id: String,
    started_utc: String,
    duration_secs: u32,
    description: String,
}

impl From<RemoteWorklogItem> for RemoteWorklogDto {
    fn from(w: RemoteWorklogItem) -> Self {
        Self {
            schema_version: 1,
            remote_worklog_id: w.remote_worklog_id,
            item_key: w.item_key,
            author_id: w.author_id,
            started_utc: w.started_utc,
            duration_secs: w.duration_secs,
            description: w.description,
        }
    }
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct IssueWorklogsDto {
    schema_version: u32,
    connection_id: String,
    issue_key: String,
    complete: bool,
    verified_user_id: String,
    items: Vec<RemoteWorklogDto>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct PublicationReceiptDto {
    schema_version: u32,
    operation_id: String,
    original_local_id: String,
    connection_id: String,
    remote_worklog_id: String,
    outcome: String,
    confirmed_at_utc: String,
}

impl From<PublicationReceiptRecord> for PublicationReceiptDto {
    fn from(r: PublicationReceiptRecord) -> Self {
        Self {
            schema_version: 1,
            operation_id: r.operation_id,
            original_local_id: r.original_local_id,
            connection_id: r.connection_id,
            remote_worklog_id: r.remote_worklog_id,
            outcome: r.outcome,
            confirmed_at_utc: r.confirmed_at_utc,
        }
    }
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct PendingOperationDto {
    schema_version: u32,
    operation_id: String,
    change_id: String,
    local_id: String,
    connection_id: String,
    target_issue_key: String,
    bound_revision: i64,
    state: String,
    created_at_utc: String,
}

impl From<PendingOperationSummary> for PendingOperationDto {
    fn from(o: PendingOperationSummary) -> Self {
        Self {
            schema_version: 1,
            operation_id: o.operation_id,
            change_id: o.change_id,
            local_id: o.local_id,
            connection_id: o.connection_id,
            target_issue_key: o.target_issue_key,
            bound_revision: o.bound_revision,
            state: o.state,
            created_at_utc: o.created_at_utc,
        }
    }
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ReceiptsAndPendingDto {
    schema_version: u32,
    receipts: Vec<PublicationReceiptDto>,
    pending_operations: Vec<PendingOperationDto>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PublishDraftRequest {
    profile_id: String,
    local_id: String,
    expected_revision: i64,
    connection_id: String,
    target_issue_key: String,
    approval_hash: String,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct WorklogBaselineDto {
    remote_worklog_id: String,
    item_key: String,
    started_utc: String,
    duration_secs: u32,
    description: String,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct PreflightConflictDto {
    kind: &'static str,
    summary: String,
    base: WorklogBaselineDto,
    local_desired: WorklogBaselineDto,
    latest_remote: Option<WorklogBaselineDto>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct PublishDraftResultDto {
    schema_version: u32,
    outcome: &'static str,
    operation_id: String,
    message: String,
    receipt: Option<PublicationReceiptDto>,
    conflict: Option<PreflightConflictDto>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ResolveSleepGapRequest {
    profile_id: String,
    expected_revision: i64,
    gap_start_epoch_secs: i64,
    gap_end_epoch_secs: i64,
    included: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct BulkDraftItemRequest {
    #[serde(default)]
    project_id: Option<String>,
    #[serde(default)]
    task_id: Option<String>,
    #[serde(default)]
    connection_id: Option<String>,
    #[serde(default)]
    target_issue_key: Option<String>,
    duration_input: String,
    start_local_iso: String,
    iana_zone: String,
    description: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CreateBulkWorklogsRequest {
    profile_id: String,
    items: Vec<BulkDraftItemRequest>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct IssueTransitionDto {
    transition_id: String,
    name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ExecuteTransitionRequest {
    profile_id: String,
    connection_id: String,
    issue_key: String,
    transition_id: String,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct TransitionResultDto {
    schema_version: u32,
    outcome: &'static str,
    issue_key: String,
    transition_id: String,
    message: String,
    refreshed_issue: Option<ExternalIssueDto>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct StageRemoteEditRequest {
    profile_id: String,
    connection_id: String,
    issue_key: String,
    remote_worklog_id: String,
    base_started_utc: String,
    base_duration_secs: u32,
    base_description: String,
    duration_input: String,
    start_local_iso: String,
    iana_zone: String,
    description: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct OperationScopedRequest {
    profile_id: String,
    operation_id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ReconcileLinkRequest {
    profile_id: String,
    operation_id: String,
    remote_worklog_id: String,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ReconciliationCheckDto {
    schema_version: u32,
    operation: PendingOperationDto,
    strong_evidence_remote_id: Option<String>,
    evidence_reason: Option<String>,
    candidate_count: usize,
    candidates: Vec<RemoteWorklogDto>,
}

fn ensure_business_unlocked(
    lock_state: &tauri::State<'_, Mutex<AppLockState>>,
    inst_state: &tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<(), String> {
    let lock_guard = lock_state
        .lock()
        .map_err(|_| "App lock state poisoned.".to_owned())?;
    lock_guard
        .authorize(CommandAuthClass::BusinessData)
        .map_err(str::to_owned)?;
    let inst_guard = inst_state
        .lock()
        .map_err(|_| "Instance ownership state poisoned.".to_owned())?;
    if inst_guard.snapshot().locked {
        return Err(PROFILE_LOCKED_ERROR.to_owned());
    }
    Ok(())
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

/// Reads sanitized single-instance ownership and lock state (main window only).
#[tauri::command]
fn instance_ownership_status(
    window: tauri::Window,
    state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<InstanceOwnershipDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    let visible = window.is_visible().unwrap_or(true);
    let guard = state
        .lock()
        .map_err(|_| "Instance ownership state lock poisoned.".to_owned())?;
    Ok(InstanceOwnershipDto::from_snapshot(
        guard.snapshot(),
        visible,
    ))
}

/// Pre-release developer diagnostic only (JWD-089): toggles lock state to verify duplicate launch never unlocks.
#[tauri::command]
fn dev_set_diagnostic_lock_state(
    window: tauri::Window,
    payload: SetDiagnosticLockRequest,
    state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
    jira: tauri::State<'_, JiraServiceState>,
) -> Result<InstanceOwnershipDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    let visible = window.is_visible().unwrap_or(true);
    if payload.locked {
        jira.purge_session_caches();
    }
    let mut guard = state
        .lock()
        .map_err(|_| "Instance ownership state lock poisoned.".to_owned())?;
    Ok(InstanceOwnershipDto::from_snapshot(
        guard.set_locked(payload.locked),
        visible,
    ))
}

/// Pre-release developer diagnostic only (JWD-089): hides the main window to verify duplicate launch restores it.
#[tauri::command]
async fn dev_hide_main_window(window: tauri::Window) -> Result<bool, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    window
        .hide()
        .map_err(|err| format!("Failed to hide main window: {err}"))?;
    Ok(true)
}

/// Reads sanitized SQLite schema/migration diagnostics without querying business data (JWD-007).
#[tauri::command]
fn storage_diagnostics(
    window: tauri::Window,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
) -> Result<StorageDiagnosticsDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    let guard = state
        .lock()
        .map_err(|_| "Storage state lock poisoned.".to_owned())?;
    match &*guard {
        ManagedStorage::Ready(storage) => storage.diagnostics().map(StorageDiagnosticsDto::from),
        ManagedStorage::Failed(guidance) => Ok(StorageDiagnosticsDto {
            schema_version: 1,
            initialized: false,
            db_schema_version: 0,
            expected_schema_version: worklog_core::storage::CURRENT_SCHEMA_VERSION,
            migrations_applied: 0,
            foreign_keys_enabled: false,
            journal_mode: "unavailable".to_owned(),
            table_count: 0,
            has_published_history_table: false,
            recovery_guidance: Some(guidance.clone()),
        }),
    }
}

/// Reads the local personal profile if one has been created (JWD-060).
#[tauri::command]
fn workspace_get_profile(
    window: tauri::Window,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<Option<WorkspaceProfileDto>, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    with_ready_storage(&state, |storage| {
        storage
            .get_active_profile()
            .map(|opt| opt.map(WorkspaceProfileDto::from))
    })
}

/// Creates the single device-local personal profile offline without provider setup (JWD-060).
#[tauri::command]
fn workspace_create_profile(
    window: tauri::Window,
    payload: CreateProfileRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<WorkspaceProfileDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    with_ready_storage(&state, |storage| {
        storage
            .create_profile(&payload.display_name)
            .map(WorkspaceProfileDto::from)
    })
}

/// Lists local projects for the active profile (JWD-062).
#[tauri::command]
fn workspace_list_projects(
    window: tauri::Window,
    payload: ListProjectsRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<Vec<LocalProjectDto>, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    with_ready_storage(&state, |storage| {
        storage
            .list_projects(&payload.profile_id, payload.include_archived)
            .map(|items| items.into_iter().map(LocalProjectDto::from).collect())
    })
}

/// Creates a local project offline (JWD-062).
#[tauri::command]
fn workspace_create_project(
    window: tauri::Window,
    payload: CreateProjectRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<LocalProjectDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    with_ready_storage(&state, |storage| {
        storage
            .create_project(&payload.profile_id, &payload.name)
            .map(LocalProjectDto::from)
    })
}

/// Renames a local project offline (JWD-062).
#[tauri::command]
fn workspace_rename_project(
    window: tauri::Window,
    payload: RenameProjectRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<LocalProjectDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    with_ready_storage(&state, |storage| {
        storage
            .rename_project(&payload.profile_id, &payload.project_id, &payload.name)
            .map(LocalProjectDto::from)
    })
}

/// Archives or unarchives a local project without removing historical worklogs (JWD-062).
#[tauri::command]
fn workspace_set_project_archived(
    window: tauri::Window,
    payload: ArchiveProjectRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<LocalProjectDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    with_ready_storage(&state, |storage| {
        storage
            .set_project_archived(&payload.profile_id, &payload.project_id, payload.archived)
            .map(LocalProjectDto::from)
    })
}

/// Lists optional local tasks for a project (JWD-062).
#[tauri::command]
fn workspace_list_tasks(
    window: tauri::Window,
    payload: ListTasksRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<Vec<LocalTaskDto>, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    with_ready_storage(&state, |storage| {
        storage
            .list_tasks(
                &payload.profile_id,
                &payload.project_id,
                payload.include_archived,
            )
            .map(|items| items.into_iter().map(LocalTaskDto::from).collect())
    })
}

/// Creates an optional local task under a project (JWD-062).
#[tauri::command]
fn workspace_create_task(
    window: tauri::Window,
    payload: CreateTaskRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<LocalTaskDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    with_ready_storage(&state, |storage| {
        storage
            .create_task(&payload.profile_id, &payload.project_id, &payload.title)
            .map(LocalTaskDto::from)
    })
}

/// Renames a local task offline (JWD-062).
#[tauri::command]
fn workspace_rename_task(
    window: tauri::Window,
    payload: RenameTaskRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<LocalTaskDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    with_ready_storage(&state, |storage| {
        storage
            .rename_task(&payload.profile_id, &payload.task_id, &payload.title)
            .map(LocalTaskDto::from)
    })
}

/// Archives or unarchives a local task without removing historical worklogs (JWD-062).
#[tauri::command]
fn workspace_set_task_archived(
    window: tauri::Window,
    payload: ArchiveTaskRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<LocalTaskDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    with_ready_storage(&state, |storage| {
        storage
            .set_task_archived(&payload.profile_id, &payload.task_id, payload.archived)
            .map(LocalTaskDto::from)
    })
}

/// Lists durable local worklog drafts for a profile (JWD-063).
#[tauri::command]
fn workspace_list_worklogs(
    window: tauri::Window,
    payload: ListWorklogsRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<Vec<LocalWorklogDto>, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    with_ready_storage(&state, |storage| {
        let kinds = storage.list_pending_change_kinds(&payload.profile_id)?;
        storage.list_worklogs(&payload.profile_id).map(|items| {
            items
                .into_iter()
                .map(|r| {
                    let meta = kinds.get(&r.local_id).cloned();
                    let mut dto = LocalWorklogDto::from(r);
                    if let Some((kind, split_gid)) = meta {
                        dto.change_kind = Some(kind);
                        dto.split_group_id = split_gid;
                    }
                    dto
                })
                .collect()
        })
    })
}

/// Saves a local worklog draft offline, optionally bound to a verified external destination (JWD-063, JWD-014).
#[tauri::command]
fn workspace_create_worklog(
    window: tauri::Window,
    payload: CreateWorklogRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<LocalWorklogDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    with_ready_storage(&state, |storage| {
        let saved = storage.create_worklog_with_destination(
            &payload.profile_id,
            payload.project_id.as_deref(),
            payload.task_id.as_deref(),
            payload.connection_id.as_deref(),
            payload.target_issue_key.as_deref(),
            &payload.duration_input,
            &payload.start_local_iso,
            &payload.iana_zone,
            &payload.description,
        )?;
        if let (Some(cid), Some(ikey)) = (&saved.connection_id, &saved.target_issue_key) {
            let _ = storage.record_recent_item(
                &payload.profile_id,
                "external_item",
                ikey,
                Some(cid),
                ikey,
            );
        } else if let Some(tid) = &saved.task_id {
            let _ = storage.record_recent_item(&payload.profile_id, "local_task", tid, None, tid);
        }
        Ok(LocalWorklogDto::from(saved))
    })
}

/// Binds or unbinds an existing local draft to zero or one verified external destination (JWD-064).
#[tauri::command]
fn workspace_bind_draft_destination(
    window: tauri::Window,
    payload: BindDraftDestinationRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<LocalWorklogDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    with_ready_storage(&state, |storage| {
        storage
            .bind_draft_destination(
                &payload.profile_id,
                &payload.local_id,
                payload.expected_revision,
                payload.connection_id.as_deref(),
                payload.target_issue_key.as_deref(),
            )
            .map(LocalWorklogDto::from)
    })
}

/// Updates an existing local worklog draft with optimistic revision checking (JWD-063).
#[tauri::command]
fn workspace_update_worklog(
    window: tauri::Window,
    payload: UpdateWorklogRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<LocalWorklogDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    with_ready_storage(&state, |storage| {
        storage
            .update_worklog(
                &payload.profile_id,
                &payload.local_id,
                payload.expected_revision,
                payload.project_id.as_deref(),
                payload.task_id.as_deref(),
                &payload.duration_input,
                &payload.start_local_iso,
                &payload.iana_zone,
                &payload.description,
            )
            .map(LocalWorklogDto::from)
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ClockNowRequest {
    iana_zone: String,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ClockNowDto {
    schema_version: u32,
    iana_zone: String,
    local_iso: String,
}

/// Current local date/time in the requested zone, falling back to an explicit UTC (JWD-151).
fn clock_now_in(iana_zone: &str, now_utc: &str) -> Result<ClockNowDto, String> {
    let (zone, local_iso) = match local_iso_in_zone(now_utc, iana_zone) {
        Ok(local) => (iana_zone.trim(), local),
        Err(_) => ("UTC", local_iso_in_zone(now_utc, "UTC")?),
    };
    Ok(ClockNowDto {
        schema_version: 1,
        iana_zone: zone.to_owned(),
        local_iso,
    })
}

#[tauri::command]
fn clock_now(window: tauri::Window, payload: ClockNowRequest) -> Result<ClockNowDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    clock_now_in(&payload.iana_zone, &current_utc_iso())
}

/// Computes the bounded local-only daily summary and Rust-calculated total (JWD-088).
#[tauri::command]
fn workspace_daily_summary(
    window: tauri::Window,
    payload: DailySummaryRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<LocalDailySummaryDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    let all_entries =
        with_ready_storage(&state, |storage| storage.list_worklogs(&payload.profile_id))?;
    let summary =
        compute_local_daily_summary(&all_entries, &payload.local_date, &payload.iana_zone)?;
    Ok(LocalDailySummaryDto {
        schema_version: 1,
        local_date: summary.local_date,
        iana_zone: summary.iana_zone,
        scope_label: summary.scope_label,
        total_seconds: summary.total_seconds,
        total_matching_entries: summary.total_matching_entries,
        entries: summary
            .entries
            .into_iter()
            .map(LocalWorklogDto::from)
            .collect(),
    })
}

/// Queries live Windows `UserConsentVerifier` availability and app lock status (JWD-061).
#[tauri::command]
fn app_lock_status(
    window: tauri::Window,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
) -> Result<AppLockStatusDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    let avail = WindowsUserConsentVerifier.check_availability();
    let mut guard = lock_state
        .lock()
        .map_err(|_| "App lock state poisoned.".to_owned())?;
    Ok(AppLockStatusDto::from(guard.snapshot(avail)))
}

/// Lock state to start with. An unreadable preference locks rather than exposing data.
fn lock_state_at_startup(storage: &AppStorage) -> AppLockState {
    match storage.get_active_profile() {
        Ok(profile) => AppLockState::restored(profile.is_some_and(|p| p.lock_enabled)),
        Err(_) => AppLockState::restored(true),
    }
}

fn change_app_lock(
    enabled: bool,
    window: &tauri::Window,
    state: &tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: &tauri::State<'_, Mutex<AppLockState>>,
) -> Result<AppLockStatusDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    let mut guard = lock_state
        .lock()
        .map_err(|_| "App lock state poisoned.".to_owned())?;
    guard
        .change_enabled(enabled, &WindowsUserConsentVerifier, |value| {
            with_ready_storage(state, |storage| storage.set_lock_enabled(value))
        })
        .map(AppLockStatusDto::from)
}

/// Enables optional Windows app lock after genuine OS verification (JWD-061).
#[tauri::command]
async fn app_lock_enable(
    window: tauri::Window,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
) -> Result<AppLockStatusDto, String> {
    change_app_lock(true, &window, &state, &lock_state)
}

/// Locks the application when optional app lock is enabled and purges transient RAM caches (JWD-061, JWD-066).
#[tauri::command]
fn app_lock_lock(
    window: tauri::Window,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
    jira: tauri::State<'_, JiraServiceState>,
) -> Result<AppLockStatusDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    let avail = WindowsUserConsentVerifier.check_availability();
    let snap = {
        let mut guard = lock_state
            .lock()
            .map_err(|_| "App lock state poisoned.".to_owned())?;
        guard.lock(avail)?
    };
    jira.purge_session_caches();
    if let Ok(mut inst) = inst_state.lock() {
        let _ = inst.set_locked(true);
    }
    Ok(AppLockStatusDto::from(snap))
}

/// Unlocks the application only after genuine Windows OS verification succeeds (JWD-061).
#[tauri::command]
async fn app_lock_unlock(
    window: tauri::Window,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<AppLockStatusDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    let snap = {
        let mut guard = lock_state
            .lock()
            .map_err(|_| "App lock state poisoned.".to_owned())?;
        guard.unlock(&WindowsUserConsentVerifier)?
    };
    if let Ok(mut inst) = inst_state.lock() {
        let _ = inst.set_locked(snap.locked);
    }
    Ok(AppLockStatusDto::from(snap))
}

/// Disables optional app lock after genuine Windows OS verification succeeds (JWD-061).
#[tauri::command]
async fn app_lock_disable(
    window: tauri::Window,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<AppLockStatusDto, String> {
    let status = change_app_lock(false, &window, &state, &lock_state)?;
    if let Ok(mut inst) = inst_state.lock() {
        let _ = inst.set_locked(false);
    }
    Ok(status)
}

/// Lists saved Jira connections for a profile without exposing tokens (JWD-009).
#[tauri::command]
fn jira_list_connections(
    window: tauri::Window,
    payload: ListConnectionsRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<JiraConnectionsListDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    let list = with_ready_storage(&state, |storage| {
        storage.list_connections(&payload.profile_id)
    })?;
    Ok(JiraConnectionsListDto {
        schema_version: 1,
        auth_mode_disclosure: JIRA_API_TOKEN_DISCLOSURE,
        connections: list.into_iter().map(JiraConnectionDto::from).collect(),
    })
}

/// Verifies `/myself` and persists a Jira Cloud account connection with OS-held API token (JWD-009).
#[tauri::command]
async fn jira_connect_account(
    window: tauri::Window,
    payload: ConnectJiraRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    jira: tauri::State<'_, JiraServiceState>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<ConnectJiraResultDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    let (record, updated_existing, verified_display_name, disclosure) =
        with_ready_storage(&state, |storage| {
            jira.verify_and_save_connection(
                storage,
                &payload.profile_id,
                &payload.site_url,
                &payload.email,
                &payload.api_token,
                payload.safe_name.as_deref(),
            )
        })?;
    Ok(ConnectJiraResultDto {
        schema_version: 1,
        connection: JiraConnectionDto::from(record),
        updated_existing,
        verified_display_name,
        auth_mode_disclosure: disclosure,
    })
}

/// Tests an existing Jira connection using its OS-held API token (JWD-009).
#[tauri::command]
async fn jira_test_connection(
    window: tauri::Window,
    payload: ConnectionScopedRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    jira: tauri::State<'_, JiraServiceState>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<TestJiraConnectionDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    let (verified_account_id, verified_display_name, site_url) =
        with_ready_storage(&state, |storage| {
            jira.test_connection(storage, &payload.profile_id, &payload.connection_id)
        })?;
    Ok(TestJiraConnectionDto {
        schema_version: 1,
        ok: true,
        verified_account_id,
        verified_display_name,
        site_url,
    })
}

/// Loads all cursor pages of the assigned-issue query into session memory (JWD-010).
#[tauri::command]
async fn jira_load_assigned_issues(
    window: tauri::Window,
    payload: ConnectionScopedRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    jira: tauri::State<'_, JiraServiceState>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<AssignedIssuesListDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    let items = with_ready_storage(&state, |storage| {
        jira.load_assigned_issues(storage, &payload.profile_id, &payload.connection_id)
    })?;
    Ok(AssignedIssuesListDto {
        schema_version: 1,
        connection_id: payload.connection_id,
        jql: ASSIGNED_ISSUES_JQL,
        complete: true,
        assigned_count: items.len(),
        items: items.into_iter().map(ExternalIssueDto::from).collect(),
    })
}

/// Browses the loaded assigned-issue list with sorting and text filtering (JWD-010).
#[tauri::command]
fn jira_browse_assigned_issues(
    window: tauri::Window,
    payload: BrowseAssignedIssuesRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    jira: tauri::State<'_, JiraServiceState>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<AssignedIssuesListDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    // Verify connection belongs to profile
    let exists = with_ready_storage(&state, |storage| {
        storage.get_connection(&payload.profile_id, &payload.connection_id)
    })?;
    if exists.is_none() {
        return Err("Connection not found for this profile.".to_owned());
    }
    let sort = IssueSortField::parse(&payload.sort_by);
    let guard = jira
        .issues
        .lock()
        .map_err(|_| "Session issues store lock poisoned.".to_owned())?;
    let complete = guard.is_assigned_complete(&payload.connection_id);
    let assigned_count = guard.assigned_keys(&payload.connection_id).len();
    let items = guard.browse_assigned(&payload.connection_id, sort, &payload.filter_text);
    Ok(AssignedIssuesListDto {
        schema_version: 1,
        connection_id: payload.connection_id,
        jql: ASSIGNED_ISSUES_JQL,
        complete,
        assigned_count,
        items: items.into_iter().map(ExternalIssueDto::from).collect(),
    })
}

/// Finds and inspects an issue by validated key without altering assigned membership (JWD-011).
#[tauri::command]
async fn jira_find_issue_by_key(
    window: tauri::Window,
    payload: FindIssueByKeyRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    jira: tauri::State<'_, JiraServiceState>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<ExternalIssueDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    let item = with_ready_storage(&state, |storage| {
        jira.find_issue_by_key(
            storage,
            &payload.profile_id,
            &payload.connection_id,
            &payload.issue_key,
        )
    })?;
    Ok(ExternalIssueDto::from(item))
}

/// Validates a strict HTTPS Jira issue browse URL before external navigation (JWD-011).
#[tauri::command]
fn jira_validate_external_issue_url(
    window: tauri::Window,
    payload: FindIssueByKeyRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    jira: tauri::State<'_, JiraServiceState>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<String, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    with_ready_storage(&state, |storage| {
        jira.validated_external_issue_url(
            storage,
            &payload.profile_id,
            &payload.connection_id,
            &payload.issue_key,
        )
    })
}

/// Fetches remote worklogs for one issue into bounded session RAM only (never SQLite; JWD-066).
#[tauri::command]
async fn jira_fetch_issue_worklogs(
    window: tauri::Window,
    payload: FindIssueByKeyRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    jira: tauri::State<'_, JiraServiceState>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<IssueWorklogsDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    let (items, complete, verified_user_id) = with_ready_storage(&state, |storage| {
        jira.fetch_issue_worklogs(
            storage,
            &payload.profile_id,
            &payload.connection_id,
            &payload.issue_key,
        )
    })?;
    Ok(IssueWorklogsDto {
        schema_version: 1,
        connection_id: payload.connection_id,
        issue_key: payload.issue_key.trim().to_ascii_uppercase(),
        complete,
        verified_user_id,
        items: items.into_iter().map(RemoteWorklogDto::from).collect(),
    })
}

/// Executes one explicitly confirmed draft publication (create or preflighted staged update; JWD-013, JWD-065, JWD-067, JWD-021).
#[tauri::command]
async fn jira_publish_draft(
    window: tauri::Window,
    payload: PublishDraftRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    jira: tauri::State<'_, JiraServiceState>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<PublishDraftResultDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    let outcome = with_ready_storage(&state, |storage| {
        jira.publish_staged_edit(
            storage,
            &payload.profile_id,
            &payload.local_id,
            payload.expected_revision,
            &payload.connection_id,
            &payload.target_issue_key,
            &payload.approval_hash,
        )
    })?;
    match outcome {
        PublishDraftOutcome::Confirmed { receipt } => Ok(PublishDraftResultDto {
            schema_version: 1,
            outcome: "confirmed",
            operation_id: receipt.operation_id.clone(),
            message: format!(
                "Published to Jira (remote worklog {}, {}). Draft removed; minimal receipt saved.",
                receipt.remote_worklog_id, receipt.outcome
            ),
            receipt: Some(PublicationReceiptDto::from(receipt)),
            conflict: None,
        }),
        PublishDraftOutcome::Rejected {
            operation_id,
            message,
        } => Ok(PublishDraftResultDto {
            schema_version: 1,
            outcome: "rejected",
            operation_id,
            message,
            receipt: None,
            conflict: None,
        }),
        PublishDraftOutcome::NeedsChecking {
            operation_id,
            reason,
        } => Ok(PublishDraftResultDto {
            schema_version: 1,
            outcome: "needs_checking",
            operation_id,
            message: reason,
            receipt: None,
            conflict: None,
        }),
        PublishDraftOutcome::Conflict {
            operation_id,
            conflict,
        } => {
            let conflict = *conflict;
            Ok(PublishDraftResultDto {
                schema_version: 1,
                outcome: "conflict",
                operation_id,
                message: conflict.summary.clone(),
                receipt: None,
                conflict: Some(PreflightConflictDto {
                    kind: conflict.kind.as_str(),
                    summary: conflict.summary,
                    base: WorklogBaselineDto {
                        remote_worklog_id: conflict.base.remote_worklog_id,
                        item_key: conflict.base.item_key,
                        started_utc: conflict.base.started_utc,
                        duration_secs: conflict.base.duration_secs,
                        description: conflict.base.description,
                    },
                    local_desired: WorklogBaselineDto {
                        remote_worklog_id: conflict.local_desired.remote_worklog_id,
                        item_key: conflict.local_desired.item_key,
                        started_utc: conflict.local_desired.started_utc,
                        duration_secs: conflict.local_desired.duration_secs,
                        description: conflict.local_desired.description,
                    },
                    latest_remote: conflict.latest_remote.map(|r| WorklogBaselineDto {
                        remote_worklog_id: r.remote_worklog_id,
                        item_key: r.item_key,
                        started_utc: r.started_utc,
                        duration_secs: r.duration_secs,
                        description: r.description,
                    }),
                }),
            })
        }
    }
}

/// Lists minimal publication receipts and unresolved pending operations for a profile (JWD-065, JWD-091).
#[tauri::command]
fn jira_list_receipts_and_pending(
    window: tauri::Window,
    payload: ListConnectionsRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<ReceiptsAndPendingDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    let (receipts, pending) = with_ready_storage(&state, |storage| {
        let r = storage.list_receipts(&payload.profile_id)?;
        let p = storage.list_pending_operations(&payload.profile_id)?;
        Ok((r, p))
    })?;
    Ok(ReceiptsAndPendingDto {
        schema_version: 1,
        receipts: receipts
            .into_iter()
            .map(PublicationReceiptDto::from)
            .collect(),
        pending_operations: pending.into_iter().map(PendingOperationDto::from).collect(),
    })
}

/// Checks bounded remote worklogs in session RAM for strong evidence of a Needs checking op (JWD-091).
#[tauri::command]
async fn jira_reconcile_check_candidates(
    window: tauri::Window,
    payload: OperationScopedRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    jira: tauri::State<'_, JiraServiceState>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<ReconciliationCheckDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    let (op, match_res, candidates) = with_ready_storage(&state, |storage| {
        jira.check_reconciliation_candidates(storage, &payload.profile_id, &payload.operation_id)
    })?;
    let (strong_id, reason, count) = match match_res {
        ReconciliationMatch::StrongEvidence {
            remote_worklog_id,
            evidence_reason,
        } => (
            Some(remote_worklog_id),
            Some(evidence_reason.to_owned()),
            candidates.len(),
        ),
        ReconciliationMatch::InsufficientEvidence { candidate_count } => {
            (None, None, candidate_count)
        }
    };
    Ok(ReconciliationCheckDto {
        schema_version: 1,
        operation: PendingOperationDto::from(op),
        strong_evidence_remote_id: strong_id,
        evidence_reason: reason,
        candidate_count: count,
        candidates: candidates.into_iter().map(RemoteWorklogDto::from).collect(),
    })
}

/// Links a verified remote worklog ID to resolve Needs checking without replaying any write (JWD-091).
#[tauri::command]
fn jira_reconcile_link_confirmed(
    window: tauri::Window,
    payload: ReconcileLinkRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    jira: tauri::State<'_, JiraServiceState>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<PublicationReceiptDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    let receipt = with_ready_storage(&state, |storage| {
        jira.reconcile_link_confirmed(
            storage,
            &payload.profile_id,
            &payload.operation_id,
            &payload.remote_worklog_id,
        )
    })?;
    Ok(PublicationReceiptDto::from(receipt))
}

/// Marks a Needs checking operation as confirmed not-applied so the user may review/confirm again (JWD-091).
#[tauri::command]
fn jira_reconcile_mark_not_applied(
    window: tauri::Window,
    payload: OperationScopedRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<bool, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    with_ready_storage(&state, |storage| {
        storage.reconcile_mark_not_applied(&payload.profile_id, &payload.operation_id)?;
        Ok(true)
    })
}

/// Reads the persisted active timer state (main and restricted floating-timer windows; JWD-016, JWD-018).
#[tauri::command]
fn timer_get_state(
    window: tauri::Window,
    payload: ProfileScopedTimerRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<Option<ActiveTimerDto>, String> {
    validate_timer_window(window.label()).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    with_ready_storage(&state, |storage| {
        storage
            .get_active_timer(&payload.profile_id)
            .map(|opt| opt.map(ActiveTimerDto::from_record))
    })
}

/// Starts a single persisted timer for the active profile (main window only; JWD-016, JWD-017).
#[tauri::command]
fn timer_start(
    window: tauri::Window,
    app: tauri::AppHandle,
    payload: StartTimerRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<ActiveTimerDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    let dto = with_ready_storage(&state, |storage| {
        storage
            .start_timer(
                &payload.profile_id,
                payload.project_id.as_deref(),
                payload.task_id.as_deref(),
                payload.connection_id.as_deref(),
                payload.target_issue_key.as_deref(),
                &payload.description,
            )
            .map(ActiveTimerDto::from_record)
    })?;
    emit_timer_update(&app, Some(&dto), false);
    Ok(dto)
}

/// Idempotently pauses the active timer from either main or floating-timer window (JWD-016, JWD-018).
#[tauri::command]
fn timer_pause(
    window: tauri::Window,
    app: tauri::AppHandle,
    payload: ProfileScopedTimerRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<ActiveTimerDto, String> {
    validate_timer_window(window.label()).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    let dto = with_ready_storage(&state, |storage| {
        storage
            .pause_timer(&payload.profile_id)
            .map(ActiveTimerDto::from_record)
    })?;
    emit_timer_update(&app, Some(&dto), false);
    Ok(dto)
}

/// Idempotently resumes the active timer from either main or floating-timer window (JWD-016, JWD-018).
#[tauri::command]
fn timer_resume(
    window: tauri::Window,
    app: tauri::AppHandle,
    payload: ProfileScopedTimerRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<ActiveTimerDto, String> {
    validate_timer_window(window.label()).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    let dto = with_ready_storage(&state, |storage| {
        storage
            .resume_timer(&payload.profile_id)
            .map(ActiveTimerDto::from_record)
    })?;
    emit_timer_update(&app, Some(&dto), false);
    Ok(dto)
}

/// Opens timer review without finalizing or deleting the active timer (main window only; JWD-017).
#[tauri::command]
fn timer_open_review(
    window: tauri::Window,
    app: tauri::AppHandle,
    payload: ProfileScopedTimerRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<ActiveTimerDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    let dto = with_ready_storage(&state, |storage| {
        storage
            .open_timer_review(&payload.profile_id)
            .map(ActiveTimerDto::from_record)
    })?;
    emit_timer_update(&app, Some(&dto), false);
    Ok(dto)
}

/// Cancels timer review, preserving the exact active session (main window only; JWD-017).
#[tauri::command]
fn timer_cancel_review(
    window: tauri::Window,
    app: tauri::AppHandle,
    payload: CancelTimerReviewRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<ActiveTimerDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    let dto = with_ready_storage(&state, |storage| {
        storage
            .cancel_timer_review(&payload.profile_id, payload.resume_running)
            .map(ActiveTimerDto::from_record)
    })?;
    emit_timer_update(&app, Some(&dto), false);
    Ok(dto)
}

/// Atomically saves reviewed timer as a local draft, resolves timer, and optionally starts next task (zero Jira writes; JWD-017).
#[tauri::command]
fn timer_save_local_and_resolve(
    window: tauri::Window,
    app: tauri::AppHandle,
    payload: SaveTimerDraftRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<SaveTimerDraftResultDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    let switch_next = payload.switch_next.map(|n| NextTimerTarget {
        project_id: n.project_id,
        task_id: n.task_id,
        connection_id: n.connection_id,
        target_issue_key: n.target_issue_key,
        description: n.description,
    });
    let (wl, next_opt) = with_ready_storage(&state, |storage| {
        storage.commit_timer_to_local_draft(
            &payload.profile_id,
            payload.expected_revision,
            payload.project_id.as_deref(),
            payload.task_id.as_deref(),
            payload.connection_id.as_deref(),
            payload.target_issue_key.as_deref(),
            &payload.duration_input,
            &payload.start_local_iso,
            &payload.iana_zone,
            &payload.description,
            switch_next,
        )
    })?;
    let next_dto = next_opt.map(ActiveTimerDto::from_record);
    emit_timer_update(&app, next_dto.as_ref(), false);
    Ok(SaveTimerDraftResultDto {
        schema_version: 1,
        saved_worklog: LocalWorklogDto::from(wl),
        next_timer: next_dto,
    })
}

/// Discards the active timer with optimistic revision checking; zero local worklogs and zero Jira writes (JWD-017).
#[tauri::command]
fn timer_discard(
    window: tauri::Window,
    app: tauri::AppHandle,
    payload: DiscardTimerRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<bool, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    with_ready_storage(&state, |storage| {
        storage.discard_timer(&payload.profile_id, payload.expected_revision)
    })?;
    emit_timer_update(&app, None, false);
    Ok(true)
}

/// Opens or focuses the restricted floating timer window (main window only; JWD-018).
#[tauri::command]
async fn open_floating_timer_window(
    window: tauri::Window,
    app: tauri::AppHandle,
    payload: ProfileScopedTimerRequest,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<bool, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    if let Some(existing) = app.get_webview_window(FLOATING_TIMER_WINDOW) {
        let _ = existing.unminimize();
        let _ = existing.set_focus();
        return Ok(true);
    }
    let url = format!(
        "index.html?view=floating-timer&profileId={}",
        payload.profile_id
    );
    WebviewWindowBuilder::new(&app, FLOATING_TIMER_WINDOW, WebviewUrl::App(url.into()))
        .title("Worklog Studio - Floating Timer")
        .inner_size(360.0, 220.0)
        .min_inner_size(300.0, 180.0)
        .always_on_top(true)
        .build()
        .map_err(|err| format!("Failed to open floating timer window: {err}"))?;
    Ok(true)
}

/// Closes the restricted floating timer window if open (main window only; JWD-018).
#[tauri::command]
async fn close_floating_timer_window(
    window: tauri::Window,
    app: tauri::AppHandle,
) -> Result<bool, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    if let Some(existing) = app.get_webview_window(FLOATING_TIMER_WINDOW) {
        existing
            .close()
            .map_err(|err| format!("Failed to close floating timer window: {err}"))?;
        Ok(true)
    } else {
        Ok(false)
    }
}

/// Checks whether explicit Quit requires an active-timer decision or can exit immediately (JWD-074).
#[tauri::command]
fn app_request_quit(
    window: tauri::Window,
    app: tauri::AppHandle,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    quit_guard: tauri::State<'_, QuitGuardState>,
) -> Result<QuitCheckDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    let active_timer = with_ready_storage(&state, |storage| {
        if let Some(prof) = storage.get_active_profile()? {
            storage
                .get_active_timer(&prof.profile_id)
                .map(|o| o.map(ActiveTimerDto::from_record))
        } else {
            Ok(None)
        }
    })?;
    if active_timer.is_some() {
        Ok(QuitCheckDto {
            schema_version: 1,
            outcome: "prompt_required",
            active_timer,
        })
    } else {
        quit_guard.allow_exit.store(true, Ordering::SeqCst);
        app.exit(0);
        Ok(QuitCheckDto {
            schema_version: 1,
            outcome: "exiting",
            active_timer: None,
        })
    }
}

/// Executes explicit Quit action (`pause_and_quit` or `save_local_and_quit`); failed save blocks exit (JWD-074).
#[tauri::command]
fn app_confirm_quit_action(
    window: tauri::Window,
    app: tauri::AppHandle,
    payload: ConfirmQuitActionRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
    quit_guard: tauri::State<'_, QuitGuardState>,
) -> Result<bool, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    match payload.action.as_str() {
        "pause_and_quit" => {
            if let Some(pid) = payload.profile_id.as_deref() {
                let _ = with_ready_storage(&state, |storage| storage.pause_timer(pid));
            }
            quit_guard.allow_exit.store(true, Ordering::SeqCst);
            app.exit(0);
            Ok(true)
        }
        "save_local_and_quit" => {
            ensure_business_unlocked(&lock_state, &inst_state)?;
            let save = payload
                .save_payload
                .ok_or_else(|| "Save payload is required for save_local_and_quit.".to_owned())?;
            with_ready_storage(&state, |storage| {
                storage.commit_timer_to_local_draft(
                    &save.profile_id,
                    save.expected_revision,
                    save.project_id.as_deref(),
                    save.task_id.as_deref(),
                    save.connection_id.as_deref(),
                    save.target_issue_key.as_deref(),
                    &save.duration_input,
                    &save.start_local_iso,
                    &save.iana_zone,
                    &save.description,
                    None,
                )
            })?;
            quit_guard.allow_exit.store(true, Ordering::SeqCst);
            app.exit(0);
            Ok(true)
        }
        other => Err(format!("Unsupported quit action: {other}")),
    }
}

/// Persists a wake-detected sleep-gap include/exclude decision exactly once (JWD-019).
#[tauri::command]
fn timer_resolve_sleep_gap(
    window: tauri::Window,
    app: tauri::AppHandle,
    payload: ResolveSleepGapRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<ActiveTimerDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    let dto = with_ready_storage(&state, |storage| {
        storage
            .record_timer_sleep_gap(
                &payload.profile_id,
                payload.expected_revision,
                payload.gap_start_epoch_secs,
                payload.gap_end_epoch_secs,
                payload.included,
            )
            .map(ActiveTimerDto::from_record)
    })?;
    emit_timer_update(&app, Some(&dto), false);
    Ok(dto)
}

/// Creates multiple local drafts with separate trusted targets in one atomic transaction (zero POSTs; JWD-026).
#[tauri::command]
fn workspace_create_bulk_worklogs(
    window: tauri::Window,
    payload: CreateBulkWorklogsRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<Vec<LocalWorklogDto>, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    let inputs: Vec<BulkDraftInput> = payload
        .items
        .into_iter()
        .map(|i| BulkDraftInput {
            project_id: i.project_id,
            task_id: i.task_id,
            connection_id: i.connection_id,
            target_issue_key: i.target_issue_key,
            duration_input: i.duration_input,
            start_local_iso: i.start_local_iso,
            iana_zone: i.iana_zone,
            description: i.description,
        })
        .collect();
    with_ready_storage(&state, |storage| {
        storage
            .create_bulk_worklogs(&payload.profile_id, &inputs)
            .map(|list| list.into_iter().map(LocalWorklogDto::from).collect())
    })
}

/// Lists current Jira-offered transitions for `(connection_id, issue_key)` (JWD-027).
#[tauri::command]
async fn jira_list_issue_transitions(
    window: tauri::Window,
    payload: FindIssueByKeyRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    jira: tauri::State<'_, JiraServiceState>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<Vec<IssueTransitionDto>, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    let list = with_ready_storage(&state, |storage| {
        jira.list_issue_transitions(
            storage,
            &payload.profile_id,
            &payload.connection_id,
            &payload.issue_key,
        )
    })?;
    Ok(list
        .into_iter()
        .map(|t| IssueTransitionDto {
            transition_id: t.transition_id,
            name: t.name,
        })
        .collect())
}

/// Executes an explicit, separately confirmed Jira issue status transition (JWD-027).
#[tauri::command]
async fn jira_execute_issue_transition(
    window: tauri::Window,
    payload: ExecuteTransitionRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    jira: tauri::State<'_, JiraServiceState>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<TransitionResultDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    let res = with_ready_storage(&state, |storage| {
        jira.execute_issue_transition(
            storage,
            &payload.profile_id,
            &payload.connection_id,
            &payload.issue_key,
            &payload.transition_id,
        )
    })?;
    match res {
        TransitionOutcome::Confirmed {
            issue_key,
            transition_id,
            refreshed_issue,
        } => Ok(TransitionResultDto {
            schema_version: 1,
            outcome: "confirmed",
            issue_key: issue_key.clone(),
            transition_id: transition_id.clone(),
            message: format!("Transitioned {issue_key} via transition {transition_id}."),
            refreshed_issue: refreshed_issue.map(|i| ExternalIssueDto::from(*i)),
        }),
        TransitionOutcome::Rejected { message } => Ok(TransitionResultDto {
            schema_version: 1,
            outcome: "rejected",
            issue_key: payload.issue_key,
            transition_id: payload.transition_id,
            message,
            refreshed_issue: None,
        }),
        TransitionOutcome::NeedsChecking { reason } => Ok(TransitionResultDto {
            schema_version: 1,
            outcome: "needs_checking",
            issue_key: payload.issue_key,
            transition_id: payload.transition_id,
            message: reason,
            refreshed_issue: None,
        }),
    }
}

/// Stages a local working edit against a captured remote worklog baseline (zero provider call; JWD-021).
#[tauri::command]
fn workspace_stage_remote_edit(
    window: tauri::Window,
    payload: StageRemoteEditRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<LocalWorklogDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    let base_json = serde_json::json!({
        "remoteWorklogId": payload.remote_worklog_id,
        "itemKey": payload.issue_key.trim().to_ascii_uppercase(),
        "startedUtc": payload.base_started_utc,
        "durationSecs": payload.base_duration_secs,
        "description": payload.base_description,
    })
    .to_string();
    with_ready_storage(&state, |storage| {
        let rec = storage.stage_remote_worklog_edit(
            &payload.profile_id,
            &payload.connection_id,
            &payload.issue_key,
            &base_json,
            &payload.duration_input,
            &payload.start_local_iso,
            &payload.iana_zone,
            &payload.description,
        )?;
        let mut dto = LocalWorklogDto::from(rec);
        dto.change_kind = Some("update".to_owned());
        Ok(dto)
    })
}

/// Stages a remote worklog deletion locally with captured baseline (zero provider call; JWD-022).
#[tauri::command]
fn workspace_stage_remote_delete(
    window: tauri::Window,
    payload: StageRemoteDeleteRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<LocalWorklogDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    let base_json = serde_json::json!({
        "remoteWorklogId": payload.remote_worklog_id,
        "itemKey": payload.issue_key.trim().to_ascii_uppercase(),
        "startedUtc": payload.base_started_utc,
        "durationSecs": payload.base_duration_secs,
        "description": payload.base_description,
    })
    .to_string();
    with_ready_storage(&state, |storage| {
        let rec = storage.stage_remote_worklog_delete(
            &payload.profile_id,
            &payload.connection_id,
            &payload.issue_key,
            &base_json,
            payload.base_duration_secs,
            &payload.base_started_utc,
            &payload.base_description,
        )?;
        let mut dto = LocalWorklogDto::from(rec);
        dto.change_kind = Some("delete".to_owned());
        Ok(dto)
    })
}

/// Cancels a staged pending change before send or keeps remote on conflict (JWD-022, JWD-068).
#[tauri::command]
fn workspace_undo_staged_change(
    window: tauri::Window,
    payload: UndoStagedChangeRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<bool, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    with_ready_storage(&state, |storage| {
        storage.undo_staged_pending_change(
            &payload.profile_id,
            &payload.local_id,
            payload.expected_revision,
        )?;
        Ok(true)
    })
}

/// Reads the transient session-only post-delete undo buffer if unexpired (cleared on lock/quit; JWD-022).
#[tauri::command]
fn jira_get_deleted_undo_buffer(
    window: tauri::Window,
    jira: tauri::State<'_, JiraServiceState>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<Option<DeletedUndoBufferDto>, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    let now_secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let mut guard = jira
        .deleted_undo_buffer
        .lock()
        .map_err(|_| "Undo buffer lock poisoned.".to_owned())?;
    if let Some(ref entry) = *guard {
        if now_secs <= entry.expires_at_epoch_secs {
            return Ok(Some(DeletedUndoBufferDto {
                connection_id: entry.connection_id.clone(),
                item_key: entry.item_key.clone(),
                original_remote_id: entry.original_remote_id.clone(),
                duration_secs: entry.duration_secs,
                started_utc: entry.started_utc.clone(),
                description: entry.description.clone(),
                session_only_notice: "Transient session-only buffer (cleared on lock/quit; restart cannot recreate from a minimal receipt).",
            }));
        }
    }
    *guard = None;
    Ok(None)
}

/// Recreates a NEW local draft from the transient post-delete undo buffer (requires later per-entry Publish; JWD-022).
#[tauri::command]
fn jira_recreate_from_undo_buffer(
    window: tauri::Window,
    payload: ListWorklogsRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    jira: tauri::State<'_, JiraServiceState>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<LocalWorklogDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    let now_secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let entry = {
        let mut guard = jira
            .deleted_undo_buffer
            .lock()
            .map_err(|_| "Undo buffer lock poisoned.".to_owned())?;
        let taken = guard.take();
        match taken {
            Some(e) if now_secs <= e.expires_at_epoch_secs => e,
            _ => {
                return Err(
                    "Deleted-content Undo buffer is empty or expired (cleared on lock/quit/restart)."
                        .to_owned(),
                );
            }
        }
    };
    let mins = (entry.duration_secs / 60).max(1);
    let dur_input = format!("{mins}m");
    with_ready_storage(&state, |storage| {
        storage
            .create_worklog_with_destination(
                &payload.profile_id,
                None,
                None,
                Some(&entry.connection_id),
                Some(&entry.item_key),
                &dur_input,
                &entry.started_utc,
                "UTC",
                &entry.description,
            )
            .map(LocalWorklogDto::from)
    })
}

/// Stages a two-part split group locally after Rust sum validation (zero provider calls; JWD-024, JWD-025).
#[tauri::command]
fn workspace_stage_remote_split(
    window: tauri::Window,
    payload: StageSplitRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<StageSplitResultDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    let base_json = serde_json::json!({
        "remoteWorklogId": payload.remote_worklog_id,
        "itemKey": payload.issue_key.trim().to_ascii_uppercase(),
        "startedUtc": payload.base_started_utc,
        "durationSecs": payload.base_duration_secs,
        "description": payload.base_description,
    })
    .to_string();
    with_ready_storage(&state, |storage| {
        let (gid, p1, p2) = storage.stage_remote_worklog_split(
            &payload.profile_id,
            &payload.connection_id,
            &payload.issue_key,
            &base_json,
            payload.base_duration_secs,
            &payload.part1_duration_input,
            &payload.part1_description,
            &payload.part2_duration_input,
            &payload.part2_description,
            &payload.start_local_iso,
            &payload.iana_zone,
        )?;
        let mut d1 = LocalWorklogDto::from(p1);
        d1.change_kind = Some("split".to_owned());
        d1.split_group_id = Some(gid.clone());
        let mut d2 = LocalWorklogDto::from(p2);
        d2.change_kind = Some("split".to_owned());
        d2.split_group_id = Some(gid.clone());
        Ok(StageSplitResultDto {
            schema_version: 1,
            split_group_id: gid,
            part1: d1,
            part2: d2,
        })
    })
}

/// Executes a two-part explicitly confirmed split group with per-step persistence (JWD-024, JWD-025).
#[tauri::command]
async fn jira_execute_split_group(
    window: tauri::Window,
    payload: ExecuteSplitGroupRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    jira: tauri::State<'_, JiraServiceState>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<SplitExecutionResultDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    let res = with_ready_storage(&state, |storage| {
        jira.execute_split_group(
            storage,
            &payload.profile_id,
            &payload.connection_id,
            &payload.issue_key,
            &payload.part1_local_id,
            payload.part1_expected_revision,
            &payload.part1_approval_hash,
            &payload.part2_local_id,
            payload.part2_expected_revision,
            &payload.part2_approval_hash,
        )
    })?;
    match res {
        SplitExecutionOutcome::Confirmed {
            operation_id,
            original_remote_id,
            new_part_remote_id,
            message,
        } => Ok(SplitExecutionResultDto {
            schema_version: 1,
            outcome: "confirmed",
            operation_id,
            original_remote_id: Some(original_remote_id),
            known_new_part_id: Some(new_part_remote_id),
            message,
        }),
        SplitExecutionOutcome::PartialNeedsChecking {
            operation_id,
            known_new_part_id,
            original_remote_id,
            reason,
        } => Ok(SplitExecutionResultDto {
            schema_version: 1,
            outcome: "partial_needs_checking",
            operation_id,
            original_remote_id: Some(original_remote_id),
            known_new_part_id,
            message: reason,
        }),
        SplitExecutionOutcome::Conflict {
            operation_id,
            conflict,
        } => Ok(SplitExecutionResultDto {
            schema_version: 1,
            outcome: "conflict",
            operation_id,
            original_remote_id: Some(conflict.base.remote_worklog_id),
            known_new_part_id: None,
            message: conflict.summary,
        }),
        SplitExecutionOutcome::Rejected {
            operation_id,
            message,
        } => Ok(SplitExecutionResultDto {
            schema_version: 1,
            outcome: "rejected",
            operation_id,
            original_remote_id: None,
            known_new_part_id: None,
            message,
        }),
    }
}

/// Resolves a detected conflict by revising local content and refreshing the accepted remote baseline (JWD-068).
#[tauri::command]
fn workspace_resolve_conflict_revise_local(
    window: tauri::Window,
    payload: ResolveConflictReviseRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<LocalWorklogDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    let refreshed_base_json = serde_json::json!({
        "remoteWorklogId": payload.remote_worklog_id,
        "itemKey": payload.issue_key.trim().to_ascii_uppercase(),
        "startedUtc": payload.latest_remote_started_utc,
        "durationSecs": payload.latest_remote_duration_secs,
        "description": payload.latest_remote_description,
    })
    .to_string();
    with_ready_storage(&state, |storage| {
        let rec = storage.resolve_conflict_revise_local(
            &payload.profile_id,
            &payload.local_id,
            payload.expected_revision,
            &refreshed_base_json,
            &payload.duration_input,
            &payload.start_local_iso,
            &payload.iana_zone,
            &payload.description,
        )?;
        let mut dto = LocalWorklogDto::from(rec);
        dto.change_kind = Some("update".to_owned());
        Ok(dto)
    })
}

// ---------- Summary & On-Demand History Commands (JWD-030..JWD-035) ----------

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SummaryLoadPeriodRequest {
    profile_id: String,
    /// `"week"`, `"month"`, or `"custom"`.
    period_kind: String,
    /// `"YYYY-MM-DD"` anchor or custom start date.
    start_date: String,
    /// `"YYYY-MM-DD"` custom end date (required for `"custom"`).
    end_date: Option<String>,
    iana_zone: String,
    connection_id: Option<String>,
    daily_target_secs: Option<u64>,
    force_refresh: Option<bool>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SummaryLoadHeatmapRequest {
    profile_id: String,
    anchor_year: i16,
    anchor_month: i8,
    iana_zone: String,
    connection_id: Option<String>,
    daily_target_secs: Option<u64>,
    force_refresh: Option<bool>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SummaryWorklogRowDto {
    row_id: String,
    source: String,
    local_id: Option<String>,
    connection_id: Option<String>,
    connection_label: Option<String>,
    remote_worklog_id: Option<String>,
    item_key: String,
    item_summary: String,
    project_key: String,
    project_label: String,
    local_date: String,
    started_utc_iso: String,
    duration_secs: u32,
    description: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SummaryDailyTotalDto {
    local_date: String,
    is_weekday: bool,
    total_seconds: u64,
    on_target: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SummaryWeekRowDto {
    item_key: String,
    item_summary: String,
    project_key: String,
    connection_id: Option<String>,
    day_seconds: Vec<u64>,
    total_seconds: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SummaryProjectRowDto {
    project_key: String,
    project_label: String,
    total_seconds: u64,
    entry_count: u32,
    items: Vec<SummaryProjectItemDto>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SummaryProjectItemDto {
    item_key: String,
    item_summary: String,
    total_seconds: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SummaryReportRowDto {
    item_key: String,
    item_summary: String,
    project_key: String,
    connection_id: Option<String>,
    connection_label: Option<String>,
    selected_period_seconds: u64,
    estimates_available: bool,
    original_estimate_secs: Option<u64>,
    jira_total_spent_secs: Option<u64>,
    remaining_estimate_secs: Option<u64>,
    variance_secs: Option<i64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SummaryPeriodBundleDto {
    start_date: String,
    end_date: String,
    iana_zone: String,
    scope_label: String,
    has_connections: bool,
    remote_complete: bool,
    last_refresh_utc: Option<String>,
    unavailable_scope: Option<String>,
    loaded_month_count: usize,
    requested_month_count: usize,
    total_seconds: u64,
    logged_days: u32,
    average_per_logged_day_secs: u64,
    weekday_count: u32,
    on_target_weekdays: u32,
    on_target_rate_bps: u32,
    daily_totals: Vec<SummaryDailyTotalDto>,
    needs_checking_count: u32,
    needs_checking_seconds: u64,
    rows: Vec<SummaryWorklogRowDto>,
    week_dates: Vec<String>,
    week_day_totals: Vec<u64>,
    week_rows: Vec<SummaryWeekRowDto>,
    projects: Vec<SummaryProjectRowDto>,
    report_rows: Vec<SummaryReportRowDto>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct HeatmapDayDto {
    local_date: String,
    day_of_month: i8,
    total_seconds: u64,
    distinct_issues: u32,
    hours_level: String,
    issues_level: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct HeatmapMonthDto {
    year: i16,
    month: i8,
    first_weekday_mon0: u8,
    days: Vec<HeatmapDayDto>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SummaryHeatmapDto {
    anchor_year: i16,
    anchor_month: i8,
    iana_zone: String,
    scope_label: String,
    remote_complete: bool,
    last_refresh_utc: Option<String>,
    unavailable_scope: Option<String>,
    months: Vec<HeatmapMonthDto>,
}

fn parse_ymd_str(s: &str) -> Result<(i16, i8, i8), String> {
    let parts: Vec<&str> = s.trim().split('-').collect();
    if parts.len() != 3 {
        return Err("Date must be formatted as YYYY-MM-DD.".to_owned());
    }
    let y: i16 = parts[0]
        .parse()
        .map_err(|_| "Invalid year in date.".to_owned())?;
    let m: i8 = parts[1]
        .parse()
        .map_err(|_| "Invalid month in date.".to_owned())?;
    let d: i8 = parts[2]
        .parse()
        .map_err(|_| "Invalid day in date.".to_owned())?;
    Ok((y, m, d))
}

fn parse_utc_iso_to_secs(iso: &str) -> i64 {
    worklog_core::summary::parse_utc_iso_to_secs(iso)
}

fn build_local_summary_inputs(
    storage: &storage::AppStorage,
    profile_id: &str,
    connection_filter: Option<&str>,
) -> Result<Vec<worklog_core::summary::LocalSummaryInput>, String> {
    let worklogs = storage.list_worklogs(profile_id)?;
    let projects = storage.list_projects(profile_id, true)?;
    let connections = storage.list_connections(profile_id)?;
    let pending_ops = storage.list_pending_operations(profile_id)?;

    let proj_by_id: std::collections::HashMap<String, String> = projects
        .into_iter()
        .map(|p| (p.project_id, p.name))
        .collect();
    let conn_by_id: std::collections::HashMap<String, String> = connections
        .into_iter()
        .map(|c| (c.connection_id, c.safe_name))
        .collect();
    let unknown_local_ids: std::collections::HashSet<String> = pending_ops
        .into_iter()
        .filter(|op| op.state == "unknown")
        .map(|op| op.local_id)
        .collect();

    let mut out = Vec::with_capacity(worklogs.len());
    for wl in worklogs {
        if let Some(cf) = connection_filter.filter(|s| !s.trim().is_empty()) {
            if wl.connection_id.as_deref() != Some(cf) {
                continue;
            }
        }
        let (change_kind, remote_worklog_id) = storage
            .get_summary_pending_change_meta(&wl.local_id)
            .unwrap_or_else(|_| ("create".to_owned(), None));
        let (project_key, project_label) = if let Some(ref ik) = wl.target_issue_key {
            let pk = ik.split('-').next().unwrap_or("JIRA").to_owned();
            (pk.clone(), pk)
        } else if let Some(ref pid) = wl.project_id {
            let pname = proj_by_id
                .get(pid)
                .cloned()
                .unwrap_or_else(|| "Local Project".to_owned());
            (pname.clone(), pname)
        } else {
            ("UNASSIGNED".to_owned(), "Unassigned".to_owned())
        };
        let connection_label = wl
            .connection_id
            .as_ref()
            .and_then(|cid| conn_by_id.get(cid).cloned());
        let is_needs_checking = unknown_local_ids.contains(&wl.local_id);
        let started_at_utc_secs = parse_utc_iso_to_secs(&wl.start_utc);
        out.push(worklog_core::summary::LocalSummaryInput {
            local_id: wl.local_id,
            connection_id: wl.connection_id,
            connection_label,
            remote_worklog_id,
            item_key: wl.target_issue_key.clone(),
            item_summary: wl.target_issue_key,
            project_key,
            project_label,
            started_at_utc_secs,
            started_utc_iso: wl.start_utc,
            duration_secs: wl.duration_secs,
            description: wl.description,
            change_kind,
            is_needs_checking,
        });
    }
    Ok(out)
}

#[tauri::command]
fn summary_load_period(
    window: tauri::Window,
    payload: SummaryLoadPeriodRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
    jira_state: tauri::State<'_, JiraServiceState>,
) -> Result<SummaryPeriodBundleDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;

    let start_ymd = parse_ymd_str(&payload.start_date)?;
    let kind = match payload.period_kind.as_str() {
        "week" => worklog_core::reporting::PeriodKind::WeekMonSun {
            year: start_ymd.0,
            month: start_ymd.1,
            day: start_ymd.2,
        },
        "month" => worklog_core::reporting::PeriodKind::Month {
            year: start_ymd.0,
            month: start_ymd.1,
        },
        "custom" => {
            let end_str = payload.end_date.as_deref().unwrap_or(&payload.start_date);
            let end_ymd = parse_ymd_str(end_str)?;
            worklog_core::reporting::PeriodKind::Custom {
                start: start_ymd,
                end: end_ymd,
            }
        }
        _ => return Err("Unsupported period kind; expected week, month, or custom.".to_owned()),
    };

    let range = worklog_core::reporting::compute_timezone_range(kind, &payload.iana_zone)
        .map_err(|e| e.to_string())?;
    let (months, truncated) =
        worklog_core::worklog_cache::months_covering_range(range.start_date, range.end_date);
    let daily_target_secs = payload.daily_target_secs.unwrap_or(28_800);
    let force_refresh = payload.force_refresh.unwrap_or(false);

    with_ready_storage(&state, |storage| {
        let local_inputs = build_local_summary_inputs(
            storage,
            &payload.profile_id,
            payload.connection_id.as_deref(),
        )?;
        let load = jira_state.load_summary_history_months(
            storage,
            &payload.profile_id,
            payload.connection_id.as_deref(),
            &months,
            force_refresh,
        )?;

        let remote_complete = load.has_connections && load.complete && !truncated;
        let unavailable_scope = if truncated {
            Some(format!(
                "Custom range exceeded {}-month on-demand bound; narrow range to load complete Jira history.",
                worklog_core::worklog_cache::MAX_CUSTOM_RANGE_MONTHS
            ))
        } else {
            load.unavailable_scope.clone()
        };

        let remote_inputs: Vec<worklog_core::summary::RemoteSummaryInput> = load
            .remote_items
            .iter()
            .map(|(cid, clabel, item)| {
                let meta = load
                    .issue_estimates
                    .get(&(cid.clone(), item.item_key.clone()));
                let summary = meta
                    .map(|m| m.summary.clone())
                    .unwrap_or_else(|| item.item_key.clone());
                let project_key = meta.map(|m| m.project_key.clone()).unwrap_or_else(|| {
                    item.item_key
                        .split('-')
                        .next()
                        .unwrap_or("UNASSIGNED")
                        .to_owned()
                });
                worklog_core::summary::RemoteSummaryInput {
                    connection_id: cid.clone(),
                    connection_label: clabel.clone(),
                    remote_worklog_id: item.remote_worklog_id.clone(),
                    item_key: item.item_key.clone(),
                    item_summary: summary,
                    project_key,
                    started_at_utc_secs: parse_utc_iso_to_secs(&item.started_utc),
                    started_utc_iso: item.started_utc.clone(),
                    duration_secs: item.duration_secs,
                    description: item.description.clone(),
                }
            })
            .collect();

        let bundle = worklog_core::summary::compute_summary_period_bundle(
            range,
            &local_inputs,
            &remote_inputs,
            &load.issue_estimates,
            remote_complete,
            daily_target_secs,
        )
        .map_err(|e| e.to_string())?;

        let scope_label = if !load.has_connections {
            "Local entries only; no Jira connection configured".to_owned()
        } else if remote_complete {
            "Combined (local drafts + verified Jira history)".to_owned()
        } else {
            "Local entries only; Jira history unavailable".to_owned()
        };

        Ok(SummaryPeriodBundleDto {
            start_date: format!(
                "{:04}-{:02}-{:02}",
                bundle.range.start_date.0, bundle.range.start_date.1, bundle.range.start_date.2
            ),
            end_date: format!(
                "{:04}-{:02}-{:02}",
                bundle.range.end_date.0, bundle.range.end_date.1, bundle.range.end_date.2
            ),
            iana_zone: bundle.range.iana_zone,
            scope_label,
            has_connections: load.has_connections,
            remote_complete,
            last_refresh_utc: load.last_success_utc,
            unavailable_scope,
            loaded_month_count: load.loaded_month_count,
            requested_month_count: load.requested_month_count,
            total_seconds: bundle.metrics.total_seconds,
            logged_days: bundle.metrics.logged_days,
            average_per_logged_day_secs: bundle.metrics.average_per_logged_day_secs,
            weekday_count: bundle.metrics.weekday_count,
            on_target_weekdays: bundle.metrics.on_target_weekdays,
            on_target_rate_bps: bundle.metrics.on_target_rate_bps,
            daily_totals: bundle
                .metrics
                .daily_totals
                .into_iter()
                .map(|d| SummaryDailyTotalDto {
                    local_date: format!(
                        "{:04}-{:02}-{:02}",
                        d.local_date.0, d.local_date.1, d.local_date.2
                    ),
                    is_weekday: d.is_weekday,
                    total_seconds: d.total_seconds,
                    on_target: d.on_target,
                })
                .collect(),
            needs_checking_count: bundle.needs_checking.count,
            needs_checking_seconds: bundle.needs_checking.total_seconds,
            rows: bundle
                .rows
                .into_iter()
                .map(|r| SummaryWorklogRowDto {
                    row_id: r.row_id,
                    source: match r.source {
                        worklog_core::summary::SummaryEntrySource::LocalDraft => "local".into(),
                        worklog_core::summary::SummaryEntrySource::PendingOverlay => {
                            "pending_overlay".into()
                        }
                        worklog_core::summary::SummaryEntrySource::RemoteJira => "remote".into(),
                    },
                    local_id: r.local_id,
                    connection_id: r.connection_id,
                    connection_label: r.connection_label,
                    remote_worklog_id: r.remote_worklog_id,
                    item_key: r.item_key,
                    item_summary: r.item_summary,
                    project_key: r.project_key,
                    project_label: r.project_label,
                    local_date: r.local_date,
                    started_utc_iso: r.started_utc_iso,
                    duration_secs: r.duration_secs,
                    description: r.description,
                })
                .collect(),
            week_dates: bundle.week_grid.dates,
            week_day_totals: bundle.week_grid.day_totals,
            week_rows: bundle
                .week_grid
                .rows
                .into_iter()
                .map(|w| SummaryWeekRowDto {
                    item_key: w.item_key,
                    item_summary: w.item_summary,
                    project_key: w.project_key,
                    connection_id: w.connection_id,
                    day_seconds: w.day_seconds,
                    total_seconds: w.total_seconds,
                })
                .collect(),
            projects: bundle
                .projects
                .into_iter()
                .map(|p| SummaryProjectRowDto {
                    project_key: p.project_key,
                    project_label: p.project_label,
                    total_seconds: p.total_seconds,
                    entry_count: p.entry_count,
                    items: p
                        .items
                        .into_iter()
                        .map(|(k, s, v)| SummaryProjectItemDto {
                            item_key: k,
                            item_summary: s,
                            total_seconds: v,
                        })
                        .collect(),
                })
                .collect(),
            report_rows: bundle
                .report_rows
                .into_iter()
                .map(|r| SummaryReportRowDto {
                    item_key: r.item_key,
                    item_summary: r.item_summary,
                    project_key: r.project_key,
                    connection_id: r.connection_id,
                    connection_label: r.connection_label,
                    selected_period_seconds: r.selected_period_seconds,
                    estimates_available: r.estimates_available,
                    original_estimate_secs: r.original_estimate_secs,
                    jira_total_spent_secs: r.jira_total_spent_secs,
                    remaining_estimate_secs: r.remaining_estimate_secs,
                    variance_secs: r.variance_secs,
                })
                .collect(),
        })
    })
}

#[tauri::command]
fn summary_load_heatmap(
    window: tauri::Window,
    payload: SummaryLoadHeatmapRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
    jira_state: tauri::State<'_, JiraServiceState>,
) -> Result<SummaryHeatmapDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;

    if !(1..=12).contains(&payload.anchor_month) {
        return Err("Heatmap anchor month must be between 1 and 12.".to_owned());
    }
    let months = vec![
        worklog_core::worklog_cache::shift_month(payload.anchor_year, payload.anchor_month, -2),
        worklog_core::worklog_cache::shift_month(payload.anchor_year, payload.anchor_month, -1),
        (payload.anchor_year, payload.anchor_month),
    ];
    let daily_target_secs = payload.daily_target_secs.unwrap_or(28_800);
    let force_refresh = payload.force_refresh.unwrap_or(false);

    with_ready_storage(&state, |storage| {
        let local_inputs = build_local_summary_inputs(
            storage,
            &payload.profile_id,
            payload.connection_id.as_deref(),
        )?;
        let load = jira_state.load_summary_history_months(
            storage,
            &payload.profile_id,
            payload.connection_id.as_deref(),
            &months,
            force_refresh,
        )?;
        let remote_complete = load.has_connections && load.complete;
        let remote_inputs: Vec<worklog_core::summary::RemoteSummaryInput> = load
            .remote_items
            .iter()
            .map(
                |(cid, clabel, item)| worklog_core::summary::RemoteSummaryInput {
                    connection_id: cid.clone(),
                    connection_label: clabel.clone(),
                    remote_worklog_id: item.remote_worklog_id.clone(),
                    item_key: item.item_key.clone(),
                    item_summary: item.item_key.clone(),
                    project_key: item
                        .item_key
                        .split('-')
                        .next()
                        .unwrap_or("UNASSIGNED")
                        .to_owned(),
                    started_at_utc_secs: parse_utc_iso_to_secs(&item.started_utc),
                    started_utc_iso: item.started_utc.clone(),
                    duration_secs: item.duration_secs,
                    description: item.description.clone(),
                },
            )
            .collect();

        let (_mkeys, blocks) = worklog_core::summary::compute_three_month_heatmap(
            payload.anchor_year,
            payload.anchor_month,
            &payload.iana_zone,
            &local_inputs,
            &remote_inputs,
            remote_complete,
            daily_target_secs,
        )
        .map_err(|e| e.to_string())?;

        let scope_label = if !load.has_connections {
            "Local entries only; no Jira connection configured".to_owned()
        } else if remote_complete {
            "Combined three-month window (local + Jira)".to_owned()
        } else {
            "Local entries only; Jira history unavailable".to_owned()
        };

        Ok(SummaryHeatmapDto {
            anchor_year: payload.anchor_year,
            anchor_month: payload.anchor_month,
            iana_zone: payload.iana_zone,
            scope_label,
            remote_complete,
            last_refresh_utc: load.last_success_utc,
            unavailable_scope: load.unavailable_scope,
            months: blocks
                .into_iter()
                .map(|b| HeatmapMonthDto {
                    year: b.year,
                    month: b.month,
                    first_weekday_mon0: b.first_weekday_mon0,
                    days: b
                        .days
                        .into_iter()
                        .map(|d| HeatmapDayDto {
                            local_date: d.local_date,
                            day_of_month: d.day_of_month,
                            total_seconds: d.total_seconds,
                            distinct_issues: d.distinct_issues,
                            hours_level: d.hours_level,
                            issues_level: d.issues_level,
                        })
                        .collect(),
                })
                .collect(),
        })
    })
}

// ---------- CSV Export, Notes, Templates, and Recents (JWD-036, 038, 039, 040, 041) ----------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CsvExportResultDto {
    outcome: String,
    file_path: Option<String>,
    row_count: usize,
    scope_label: String,
    remote_complete: bool,
    suggested_filename: String,
}

fn pick_save_path(default_name: &str, filter_label: &str, ext: &str) -> Option<std::path::PathBuf> {
    if std::env::var("WORKLOG_STUDIO_SYNTHETIC_DIALOG_CANCEL")
        .map(|v| v == "1")
        .unwrap_or(false)
    {
        return None;
    }
    if let Ok(dir) = std::env::var("WORKLOG_STUDIO_SYNTHETIC_DIALOG_DIR") {
        let trimmed = dir.trim();
        if !trimmed.is_empty() {
            return Some(std::path::PathBuf::from(trimmed).join(default_name));
        }
    }
    rfd::FileDialog::new()
        .add_filter(filter_label, &[ext])
        .set_file_name(default_name)
        .save_file()
}

fn pick_open_path(filter_label: &str, ext: &str) -> Option<std::path::PathBuf> {
    if std::env::var("WORKLOG_STUDIO_SYNTHETIC_DIALOG_CANCEL")
        .map(|v| v == "1")
        .unwrap_or(false)
    {
        return None;
    }
    if let Ok(path_str) = std::env::var("WORKLOG_STUDIO_SYNTHETIC_NOTES_IMPORT") {
        let trimmed = path_str.trim();
        if !trimmed.is_empty() {
            return Some(std::path::PathBuf::from(trimmed));
        }
    }
    rfd::FileDialog::new()
        .add_filter(filter_label, &[ext])
        .pick_file()
}

#[tauri::command]
fn summary_export_csv(
    window: tauri::Window,
    payload: SummaryLoadPeriodRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
    jira_state: tauri::State<'_, JiraServiceState>,
) -> Result<CsvExportResultDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;

    let start_ymd = parse_ymd_str(&payload.start_date)?;
    let kind = match payload.period_kind.as_str() {
        "week" => worklog_core::reporting::PeriodKind::WeekMonSun {
            year: start_ymd.0,
            month: start_ymd.1,
            day: start_ymd.2,
        },
        "month" => worklog_core::reporting::PeriodKind::Month {
            year: start_ymd.0,
            month: start_ymd.1,
        },
        "custom" => {
            let end_str = payload.end_date.as_deref().unwrap_or(&payload.start_date);
            let end_ymd = parse_ymd_str(end_str)?;
            worklog_core::reporting::PeriodKind::Custom {
                start: start_ymd,
                end: end_ymd,
            }
        }
        _ => return Err("Unsupported period kind; expected week, month, or custom.".to_owned()),
    };

    let range = worklog_core::reporting::compute_timezone_range(kind, &payload.iana_zone)
        .map_err(|e| e.to_string())?;
    let (months, truncated) =
        worklog_core::worklog_cache::months_covering_range(range.start_date, range.end_date);
    let daily_target_secs = payload.daily_target_secs.unwrap_or(28_800);

    let (bundle, scope_label, remote_complete) = with_ready_storage(&state, |storage| {
        let local_inputs = build_local_summary_inputs(
            storage,
            &payload.profile_id,
            payload.connection_id.as_deref(),
        )?;
        let load = jira_state.load_summary_history_months(
            storage,
            &payload.profile_id,
            payload.connection_id.as_deref(),
            &months,
            false,
        )?;
        let remote_complete = load.has_connections && load.complete && !truncated;
        let remote_inputs: Vec<worklog_core::summary::RemoteSummaryInput> = load
            .remote_items
            .iter()
            .map(|(cid, clabel, item)| {
                let meta = load
                    .issue_estimates
                    .get(&(cid.clone(), item.item_key.clone()));
                let summary = meta
                    .map(|m| m.summary.clone())
                    .unwrap_or_else(|| item.item_key.clone());
                let project_key = meta.map(|m| m.project_key.clone()).unwrap_or_else(|| {
                    item.item_key
                        .split('-')
                        .next()
                        .unwrap_or("UNASSIGNED")
                        .to_owned()
                });
                worklog_core::summary::RemoteSummaryInput {
                    connection_id: cid.clone(),
                    connection_label: clabel.clone(),
                    remote_worklog_id: item.remote_worklog_id.clone(),
                    item_key: item.item_key.clone(),
                    item_summary: summary,
                    project_key,
                    started_at_utc_secs: parse_utc_iso_to_secs(&item.started_utc),
                    started_utc_iso: item.started_utc.clone(),
                    duration_secs: item.duration_secs,
                    description: item.description.clone(),
                }
            })
            .collect();
        let bundle = worklog_core::summary::compute_summary_period_bundle(
            range,
            &local_inputs,
            &remote_inputs,
            &load.issue_estimates,
            remote_complete,
            daily_target_secs,
        )
        .map_err(|e| e.to_string())?;
        let scope_label = if !load.has_connections {
            "Local entries only; no Jira connection configured".to_owned()
        } else if remote_complete {
            "Combined (local drafts + verified Jira history)".to_owned()
        } else {
            "Local entries only; Jira history unavailable".to_owned()
        };
        Ok((bundle, scope_label, remote_complete))
    })?;

    let start_str = format!(
        "{:04}-{:02}-{:02}",
        bundle.range.start_date.0, bundle.range.start_date.1, bundle.range.start_date.2
    );
    let end_str = format!(
        "{:04}-{:02}-{:02}",
        bundle.range.end_date.0, bundle.range.end_date.1, bundle.range.end_date.2
    );
    let suggested =
        worklog_core::csv_export::suggested_csv_filename(&start_str, &end_str, remote_complete);
    let Some(target_path) = pick_save_path(&suggested, "CSV", "csv") else {
        return Ok(CsvExportResultDto {
            outcome: "cancelled".to_owned(),
            file_path: None,
            row_count: bundle.rows.len(),
            scope_label,
            remote_complete,
            suggested_filename: suggested,
        });
    };

    let csv_text =
        worklog_core::csv_export::serialize_summary_csv(&bundle, &scope_label, remote_complete);
    std::fs::write(&target_path, csv_text.as_bytes())
        .map_err(|err| format!("Failed writing CSV file {}: {err}", target_path.display()))?;

    Ok(CsvExportResultDto {
        outcome: "saved".to_owned(),
        file_path: Some(target_path.to_string_lossy().into_owned()),
        row_count: bundle.rows.len(),
        scope_label,
        remote_complete,
        suggested_filename: suggested,
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct GetNoteRequest {
    profile_id: String,
    scope_kind: String,
    scope_id: String,
    connection_id: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SaveNoteRequest {
    profile_id: String,
    scope_kind: String,
    scope_id: String,
    connection_id: Option<String>,
    body: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct NoteDto {
    note_id: String,
    scope_kind: String,
    scope_id: String,
    connection_id: Option<String>,
    body: String,
    updated_at_utc: String,
}

impl From<storage::NoteRecord> for NoteDto {
    fn from(r: storage::NoteRecord) -> Self {
        Self {
            note_id: r.note_id,
            scope_kind: r.scope_kind,
            scope_id: r.scope_id,
            connection_id: r.connection_id,
            body: r.body,
            updated_at_utc: r.updated_at_utc,
        }
    }
}

#[tauri::command]
fn notes_get(
    window: tauri::Window,
    payload: GetNoteRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<Option<NoteDto>, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    with_ready_storage(&state, |storage| {
        Ok(storage
            .get_note(
                &payload.profile_id,
                &payload.scope_kind,
                &payload.scope_id,
                payload.connection_id.as_deref(),
            )?
            .map(NoteDto::from))
    })
}

#[tauri::command]
fn notes_save(
    window: tauri::Window,
    payload: SaveNoteRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<NoteDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    let now_utc = worklog_core::summary::current_utc_iso();
    with_ready_storage(&state, |storage| {
        Ok(NoteDto::from(storage.upsert_note(
            &payload.profile_id,
            &payload.scope_kind,
            &payload.scope_id,
            payload.connection_id.as_deref(),
            &payload.body,
            &now_utc,
        )?))
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NotesFileExchangeRequest {
    profile_id: String,
    connection_id: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct NotesFileExchangeDto {
    outcome: String,
    file_path: Option<String>,
    count: usize,
    connection_id: String,
}

#[tauri::command]
fn notes_import_file(
    window: tauri::Window,
    payload: NotesFileExchangeRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<NotesFileExchangeDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    if payload.connection_id.trim().is_empty() {
        return Err("Select an explicit connection before importing issue-key notes.".to_owned());
    }
    let Some(path) = pick_open_path("Notes text", "txt") else {
        return Ok(NotesFileExchangeDto {
            outcome: "cancelled".to_owned(),
            file_path: None,
            count: 0,
            connection_id: payload.connection_id,
        });
    };
    let meta = std::fs::metadata(&path)
        .map_err(|err| format!("Failed reading file {}: {err}", path.display()))?;
    if meta.len() > worklog_core::notes::MAX_NOTES_FILE_BYTES as u64 {
        return Err(format!(
            "Notes file {} exceeds maximum size of {} bytes.",
            path.display(),
            worklog_core::notes::MAX_NOTES_FILE_BYTES
        ));
    }
    let raw = std::fs::read_to_string(&path)
        .map_err(|err| format!("Failed reading UTF-8 notes file {}: {err}", path.display()))?;
    let sections = worklog_core::notes::parse_reference_notes_file(&raw)?;
    let fallback_now = worklog_core::summary::current_utc_iso();
    with_ready_storage(&state, |storage| {
        for s in &sections {
            let ts = if s.updated_at_utc.is_empty() {
                fallback_now.as_str()
            } else {
                s.updated_at_utc.as_str()
            };
            storage.upsert_note(
                &payload.profile_id,
                "external_item",
                &s.issue_key,
                Some(&payload.connection_id),
                &s.body,
                ts,
            )?;
        }
        Ok(())
    })?;
    Ok(NotesFileExchangeDto {
        outcome: "imported".to_owned(),
        file_path: Some(path.to_string_lossy().into_owned()),
        count: sections.len(),
        connection_id: payload.connection_id,
    })
}

#[tauri::command]
fn notes_export_file(
    window: tauri::Window,
    payload: NotesFileExchangeRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<NotesFileExchangeDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    let notes = with_ready_storage(&state, |storage| {
        storage.list_connection_notes(&payload.profile_id, &payload.connection_id)
    })?;
    let sections: Vec<worklog_core::notes::ReferenceNoteSection> = notes
        .into_iter()
        .map(|n| worklog_core::notes::ReferenceNoteSection {
            issue_key: n.scope_id,
            updated_at_utc: n.updated_at_utc,
            body: n.body,
        })
        .collect();
    let Some(path) = pick_save_path("worklog-studio-notes.txt", "Notes text", "txt") else {
        return Ok(NotesFileExchangeDto {
            outcome: "cancelled".to_owned(),
            file_path: None,
            count: sections.len(),
            connection_id: payload.connection_id,
        });
    };
    let text = worklog_core::notes::serialize_reference_notes_file(&sections);
    std::fs::write(&path, text.as_bytes())
        .map_err(|err| format!("Failed writing notes file {}: {err}", path.display()))?;
    Ok(NotesFileExchangeDto {
        outcome: "exported".to_owned(),
        file_path: Some(path.to_string_lossy().into_owned()),
        count: sections.len(),
        connection_id: payload.connection_id,
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ProfileScopedIdRequest {
    profile_id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct UpsertTemplateRequest {
    profile_id: String,
    template_id: Option<String>,
    name: String,
    project_id: Option<String>,
    task_id: Option<String>,
    connection_id: Option<String>,
    target_issue_key: Option<String>,
    duration_input: String,
    description: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct DeleteTemplateRequest {
    profile_id: String,
    template_id: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct WorklogTemplateDto {
    template_id: String,
    name: String,
    project_id: Option<String>,
    task_id: Option<String>,
    connection_id: Option<String>,
    target_issue_key: Option<String>,
    duration_input: String,
    description: String,
    updated_at_utc: String,
}

impl From<storage::WorklogTemplateRecord> for WorklogTemplateDto {
    fn from(r: storage::WorklogTemplateRecord) -> Self {
        Self {
            template_id: r.template_id,
            name: r.name,
            project_id: r.project_id,
            task_id: r.task_id,
            connection_id: r.connection_id,
            target_issue_key: r.target_issue_key,
            duration_input: r.duration_input,
            description: r.description,
            updated_at_utc: r.updated_at_utc,
        }
    }
}

#[tauri::command]
fn templates_list(
    window: tauri::Window,
    payload: ProfileScopedIdRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<Vec<WorklogTemplateDto>, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    with_ready_storage(&state, |storage| {
        Ok(storage
            .list_templates(&payload.profile_id)?
            .into_iter()
            .map(WorklogTemplateDto::from)
            .collect())
    })
}

#[tauri::command]
fn templates_upsert(
    window: tauri::Window,
    payload: UpsertTemplateRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<WorklogTemplateDto, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    with_ready_storage(&state, |storage| {
        Ok(WorklogTemplateDto::from(storage.upsert_template(
            storage::UpsertTemplateInput {
                profile_id: &payload.profile_id,
                template_id: payload.template_id.as_deref(),
                name: &payload.name,
                project_id: payload.project_id.as_deref(),
                task_id: payload.task_id.as_deref(),
                connection_id: payload.connection_id.as_deref(),
                target_issue_key: payload.target_issue_key.as_deref(),
                duration_input: &payload.duration_input,
                description: &payload.description,
            },
        )?))
    })
}

#[tauri::command]
fn templates_delete(
    window: tauri::Window,
    payload: DeleteTemplateRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<bool, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    with_ready_storage(&state, |storage| {
        storage.delete_template(&payload.profile_id, &payload.template_id)
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RecentItemDto {
    recent_id: String,
    scope_kind: String,
    scope_id: String,
    connection_id: Option<String>,
    label: String,
    last_used_at_utc: String,
}

#[tauri::command]
fn recents_list(
    window: tauri::Window,
    payload: ProfileScopedIdRequest,
    state: tauri::State<'_, Mutex<ManagedStorage>>,
    lock_state: tauri::State<'_, Mutex<AppLockState>>,
    inst_state: tauri::State<'_, Mutex<InstanceOwnershipState>>,
) -> Result<Vec<RecentItemDto>, String> {
    validate_window_label(window.label(), ALLOWED_MAIN_WINDOW).map_err(str::to_owned)?;
    ensure_business_unlocked(&lock_state, &inst_state)?;
    with_ready_storage(&state, |storage| {
        Ok(storage
            .list_recent_items(&payload.profile_id)?
            .into_iter()
            .map(|r| RecentItemDto {
                recent_id: r.recent_id,
                scope_kind: r.scope_kind,
                scope_id: r.scope_id,
                connection_id: r.connection_id,
                label: r.label,
                last_used_at_utc: r.last_used_at_utc,
            })
            .collect())
    })
}

pub fn run() -> tauri::Result<()> {
    // JWD-089: Acquire OS single-instance ownership BEFORE Tauri, storage, timers, or publishers start.
    let scope = single_instance::resolve_instance_scope();
    let primary_guard = match single_instance::acquire_or_signal(&scope) {
        Ok(single_instance::StartupOwnership::Primary(guard)) => guard,
        Ok(single_instance::StartupOwnership::SecondarySignaled { delivered }) => {
            if !delivered {
                eprintln!("Secondary instance exited: primary focus pipe did not acknowledge.");
            }
            return Ok(());
        }
        Err(err) => {
            return Err(tauri::Error::Io(std::io::Error::other(err)));
        }
    };
    let ownership_scope = primary_guard.scope().to_owned();

    let jira_service =
        JiraServiceState::new().map_err(|err| tauri::Error::Io(std::io::Error::other(err)))?;

    tauri::Builder::default()
        .manage(Mutex::new(DiagnosticSequenceState::default()))
        .manage(Mutex::new(InstanceOwnershipState::new(ownership_scope)))
        .manage(Mutex::new(AppLockState::default()))
        .manage(QuitGuardState::default())
        .manage(jira_service)
        .setup(move |app| {
            let app_handle = app.handle().clone();
            primary_guard
                .start_focus_listener(move || {
                    let mut visible_after = false;
                    if let Some(main_win) = app_handle.get_webview_window(ALLOWED_MAIN_WINDOW) {
                        let _ = main_win.show();
                        let _ = main_win.unminimize();
                        let _ = main_win.set_focus();
                        visible_after = main_win.is_visible().unwrap_or(true);
                    }
                    let state_ref = app_handle.state::<Mutex<InstanceOwnershipState>>();
                    let dto = {
                        if let Ok(mut guard) = state_ref.lock() {
                            Some(InstanceOwnershipDto::from_snapshot(
                                guard.record_duplicate_focus(),
                                visible_after,
                            ))
                        } else {
                            None
                        }
                    };
                    if let Some(payload) = dto {
                        let _ = app_handle.emit(INSTANCE_FOCUS_EVENT, payload);
                    }
                })
                .map_err(std::io::Error::other)?;
            app.manage(primary_guard);

            // JWD-007: Initialize versioned SQLite storage ONLY after single-instance ownership is held.
            let default_dir = app
                .path()
                .app_local_data_dir()
                .unwrap_or_else(|_| std::env::temp_dir().join("worklog-studio"));
            let db_path = AppStorage::resolve_db_path(default_dir);
            let managed = match AppStorage::initialize(db_path) {
                Ok((storage, _diag)) => {
                    let _ = storage.reconcile_in_flight_on_startup();
                    // Restore app lock before the window can read any workspace data.
                    let restored = lock_state_at_startup(&storage);
                    if restored.is_locked() {
                        if let Ok(mut inst) = app.state::<Mutex<InstanceOwnershipState>>().lock() {
                            let _ = inst.set_locked(true);
                        }
                    }
                    if let Ok(mut lock) = app.state::<Mutex<AppLockState>>().lock() {
                        *lock = restored;
                    }
                    ManagedStorage::Ready(storage)
                }
                Err(guidance) => ManagedStorage::Failed(guidance),
            };
            app.manage(Mutex::new(managed));

            // JWD-074: Hide main window to tray on CloseRequested unless explicit Quit was confirmed.
            if let Some(main_win) = app.get_webview_window(ALLOWED_MAIN_WINDOW) {
                let app_for_close = app.handle().clone();
                main_win.on_window_event(move |event| {
                    if let WindowEvent::CloseRequested { api, .. } = event {
                        let qg = app_for_close.state::<QuitGuardState>();
                        if !qg.allow_exit.load(Ordering::SeqCst) {
                            api.prevent_close();
                            if let Some(w) = app_for_close.get_webview_window(ALLOWED_MAIN_WINDOW) {
                                let _ = w.hide();
                            }
                        }
                    }
                });
            }

            // JWD-074: Safe Windows system tray icon (zero work content in tooltip or menu).
            let show_item =
                MenuItemBuilder::with_id("tray_show", "Show Worklog Studio").build(app)?;
            let toggle_item =
                MenuItemBuilder::with_id("tray_toggle_timer", "Pause / Resume Timer").build(app)?;
            let quit_item =
                MenuItemBuilder::with_id("tray_quit", "Quit Worklog Studio").build(app)?;
            let tray_menu = MenuBuilder::new(app)
                .items(&[&show_item, &toggle_item, &quit_item])
                .build()?;
            let mut tray_builder = TrayIconBuilder::with_id("worklog-tray")
                .menu(&tray_menu)
                .tooltip(format_safe_tray_status(None, false))
                .on_menu_event(|app_handle, event| match event.id().as_ref() {
                    "tray_show" => {
                        if let Some(w) = app_handle.get_webview_window(ALLOWED_MAIN_WINDOW) {
                            let _ = w.show();
                            let _ = w.unminimize();
                            let _ = w.set_focus();
                        }
                    }
                    "tray_toggle_timer" => {
                        let lock_ref = app_handle.state::<Mutex<AppLockState>>();
                        let inst_ref = app_handle.state::<Mutex<InstanceOwnershipState>>();
                        if ensure_business_unlocked(&lock_ref, &inst_ref).is_err() {
                            return;
                        }
                        let st_ref = app_handle.state::<Mutex<ManagedStorage>>();
                        let updated_opt = with_ready_storage(&st_ref, |storage| {
                            if let Some(prof) = storage.get_active_profile()? {
                                if let Some(cur) = storage.get_active_timer(&prof.profile_id)? {
                                    let next = match cur.state {
                                        TimerState::Running => {
                                            storage.pause_timer(&prof.profile_id)?
                                        }
                                        TimerState::Paused => {
                                            storage.resume_timer(&prof.profile_id)?
                                        }
                                        TimerState::Review => cur,
                                    };
                                    return Ok(Some(ActiveTimerDto::from_record(next)));
                                }
                            }
                            Ok(None)
                        });
                        if let Ok(Some(dto)) = updated_opt {
                            emit_timer_update(app_handle, Some(&dto), false);
                        }
                    }
                    "tray_quit" => {
                        let st_ref = app_handle.state::<Mutex<ManagedStorage>>();
                        let has_timer = with_ready_storage(&st_ref, |storage| {
                            if let Some(prof) = storage.get_active_profile()? {
                                Ok(storage.get_active_timer(&prof.profile_id)?.is_some())
                            } else {
                                Ok(false)
                            }
                        })
                        .unwrap_or(false);
                        // The quit dialog needs workspace data, so a locked app just exits.
                        // The timer is stored and is offered again after unlocking.
                        let locked = app_handle
                            .state::<Mutex<AppLockState>>()
                            .lock()
                            .map_or(true, |lock| lock.is_locked());
                        if has_timer && !locked {
                            if let Some(w) = app_handle.get_webview_window(ALLOWED_MAIN_WINDOW) {
                                let _ = w.show();
                                let _ = w.unminimize();
                                let _ = w.set_focus();
                            }
                            let _ = app_handle.emit(QUIT_REQUESTED_EVENT, true);
                        } else {
                            let qg = app_handle.state::<QuitGuardState>();
                            qg.allow_exit.store(true, Ordering::SeqCst);
                            app_handle.exit(0);
                        }
                    }
                    _ => {}
                });
            if let Some(icon) = app.default_window_icon().cloned() {
                tray_builder = tray_builder.icon(icon);
            }
            let _ = tray_builder.build(app)?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            bootstrap_info,
            diagnostic_ipc_probe,
            denied_privileged_probe,
            dev_credential_roundtrip_probe,
            diagnostic_sequence_state,
            diagnostic_sequence_increment,
            open_diagnostic_child_window,
            close_diagnostic_child_window,
            instance_ownership_status,
            dev_set_diagnostic_lock_state,
            dev_hide_main_window,
            storage_diagnostics,
            workspace_get_profile,
            workspace_create_profile,
            workspace_list_projects,
            workspace_create_project,
            workspace_rename_project,
            workspace_set_project_archived,
            workspace_list_tasks,
            workspace_create_task,
            workspace_rename_task,
            workspace_set_task_archived,
            workspace_list_worklogs,
            workspace_create_worklog,
            workspace_bind_draft_destination,
            workspace_update_worklog,
            workspace_daily_summary,
            clock_now,
            app_lock_status,
            app_lock_enable,
            app_lock_lock,
            app_lock_unlock,
            app_lock_disable,
            jira_list_connections,
            jira_connect_account,
            jira_test_connection,
            jira_load_assigned_issues,
            jira_browse_assigned_issues,
            jira_find_issue_by_key,
            jira_validate_external_issue_url,
            jira_fetch_issue_worklogs,
            jira_publish_draft,
            jira_list_receipts_and_pending,
            jira_reconcile_check_candidates,
            jira_reconcile_link_confirmed,
            jira_reconcile_mark_not_applied,
            timer_get_state,
            timer_start,
            timer_pause,
            timer_resume,
            timer_open_review,
            timer_cancel_review,
            timer_save_local_and_resolve,
            timer_discard,
            open_floating_timer_window,
            close_floating_timer_window,
            app_request_quit,
            app_confirm_quit_action,
            timer_resolve_sleep_gap,
            workspace_create_bulk_worklogs,
            jira_list_issue_transitions,
            jira_execute_issue_transition,
            workspace_stage_remote_edit,
            workspace_stage_remote_delete,
            workspace_undo_staged_change,
            jira_get_deleted_undo_buffer,
            jira_recreate_from_undo_buffer,
            workspace_stage_remote_split,
            jira_execute_split_group,
            workspace_resolve_conflict_revise_local,
            summary_load_period,
            summary_load_heatmap,
            summary_export_csv,
            notes_get,
            notes_save,
            notes_import_file,
            notes_export_file,
            templates_list,
            templates_upsert,
            templates_delete,
            recents_list
        ])
        .run(tauri::generate_context!())
}

#[cfg(test)]
mod tests {
    #[test]
    fn app_lock_is_still_on_after_a_restart() {
        let path = std::env::temp_dir().join(format!("wls-applock-{}.sqlite3", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let Ok((storage, _)) = super::AppStorage::initialize(path.clone()) else {
            panic!("storage");
        };
        assert!(!super::lock_state_at_startup(&storage).is_locked());
        assert!(storage.set_lock_enabled(true).is_err(), "no profile yet");
        assert!(storage.create_profile("Synthetic").is_ok());
        assert_eq!(storage.set_lock_enabled(true), Ok(()));
        let Ok((reopened, _)) = super::AppStorage::initialize(path.clone()) else {
            panic!("restart");
        };
        assert!(super::lock_state_at_startup(&reopened).is_locked());
        assert_eq!(reopened.set_lock_enabled(false), Ok(()));
        assert!(!super::lock_state_at_startup(&reopened).is_locked());
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn clock_uses_the_requested_zone_or_an_explicit_utc_fallback() {
        let local = super::clock_now_in("Asia/Colombo", "2027-01-01T20:00:00Z");
        assert_eq!(
            local.map(|c| (c.iana_zone, c.local_iso)),
            Ok(("Asia/Colombo".to_owned(), "2027-01-02T01:30".to_owned()))
        );
        let fallback = super::clock_now_in("Not/AZone", "2027-01-01T20:00:00Z");
        assert_eq!(fallback.map(|c| c.iana_zone), Ok("UTC".to_owned()));
    }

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
