#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if let Err(error) = jira_worklog_desktop_lib::run() {
        eprintln!("Desktop startup failed: {error}");
        std::process::exit(1);
    }
}
