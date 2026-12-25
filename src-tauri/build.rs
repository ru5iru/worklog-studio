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
        ]),
    ))
    .unwrap_or_else(|error| {
        eprintln!("Tauri build metadata failed: {error}");
        std::process::exit(1);
    });
}
