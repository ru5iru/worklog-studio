use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BootstrapInfo {
    schema_version: u32,
    kind: &'static str,
    app_version: &'static str,
    business_logic_runtime: &'static str,
}

/// Metadata only; this command makes no network, credential or storage calls.
#[tauri::command]
fn bootstrap_info() -> BootstrapInfo {
    BootstrapInfo {
        schema_version: 1,
        kind: worklog_core::STARTER_KIND,
        app_version: env!("CARGO_PKG_VERSION"),
        business_logic_runtime: worklog_core::BUSINESS_LOGIC_RUNTIME,
    }
}

pub fn run() -> tauri::Result<()> {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![bootstrap_info])
        .run(tauri::generate_context!())
}
