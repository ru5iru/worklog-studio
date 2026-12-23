fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(&["bootstrap_info"])),
    )
    .unwrap_or_else(|error| {
        eprintln!("Tauri build metadata failed: {error}");
        std::process::exit(1);
    });
}
