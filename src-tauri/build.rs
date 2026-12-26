fn main() {
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(
        tauri_build::AppManifest::new().commands(&[
            "bootstrap_info",
            "diagnostic_ipc_probe",
            "denied_privileged_probe",
            "dev_credential_roundtrip_probe",
            "diagnostic_sequence_state",
            "diagnostic_sequence_increment",
            "open_diagnostic_child_window",
            "close_diagnostic_child_window",
            "instance_ownership_status",
            "dev_set_diagnostic_lock_state",
            "dev_hide_main_window",
            "storage_diagnostics",
            "workspace_get_profile",
            "workspace_create_profile",
            "workspace_list_projects",
            "workspace_create_project",
            "workspace_rename_project",
            "workspace_set_project_archived",
            "workspace_list_tasks",
            "workspace_create_task",
            "workspace_rename_task",
            "workspace_set_task_archived",
            "workspace_list_worklogs",
            "workspace_create_worklog",
            "workspace_update_worklog",
        ]),
    ))
    .unwrap_or_else(|error| {
        eprintln!("Tauri build metadata failed: {error}");
        std::process::exit(1);
    });
}
