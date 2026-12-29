//! UI-independent application core boundary.
//!
//! This starter contains metadata and pure IPC boundary validation only.
//! Jira, worklog, timer, storage and reporting behavior are specified in
//! docs/TASKS.json and not implemented.

pub mod app_lock;
pub mod backup;
pub mod conflicts;
pub mod contracts;
pub mod credentials;
pub mod csv_export;
pub mod domain;
pub mod instance;
pub mod issues;
pub mod jira_policy;
pub mod notes;
pub mod ports;
pub mod provider;
pub mod publication;
pub mod reporting;
pub mod storage;
pub mod summary;
pub mod time_input;
pub mod timer;
pub mod window_sync;
pub mod worklog_cache;
pub mod workspace;

/// Where the future authoritative application rules execute.
pub const BUSINESS_LOGIC_RUNTIME: &str = "rust";

/// Explicitly identifies the current pre-development state.
pub const STARTER_KIND: &str = "starter";

/// Only window label authorized for main diagnostic bootstrap commands.
pub const ALLOWED_MAIN_WINDOW: &str = "main";

/// Validates that an invoking window label matches the authorized window.
pub fn validate_window_label(window_label: &str, allowed_label: &str) -> Result<(), &'static str> {
    if window_label == allowed_label {
        Ok(())
    } else {
        Err("Window is not authorized to invoke this native command.")
    }
}

/// Validates a bounded ASCII diagnostic probe identifier (1..=32 chars, `[A-Za-z0-9_-]`).
pub fn validate_probe_id(probe_id: &str) -> Result<String, &'static str> {
    if probe_id.is_empty() || probe_id.len() > 32 {
        return Err("Diagnostic probeId must be between 1 and 32 ASCII characters.");
    }
    if !probe_id
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err("Diagnostic probeId contains disallowed characters.");
    }
    Ok(probe_id.to_owned())
}

#[cfg(test)]
mod tests {
    use super::{validate_probe_id, validate_window_label, ALLOWED_MAIN_WINDOW};

    #[test]
    fn accepts_authorized_window_label() {
        assert_eq!(validate_window_label("main", ALLOWED_MAIN_WINDOW), Ok(()));
    }

    #[test]
    fn rejects_unauthorized_window_label() {
        assert!(validate_window_label("floating-timer", ALLOWED_MAIN_WINDOW).is_err());
        assert!(validate_window_label("", ALLOWED_MAIN_WINDOW).is_err());
    }

    #[test]
    fn accepts_bounded_ascii_probe_id() {
        assert_eq!(validate_probe_id("jwd-002_ok"), Ok("jwd-002_ok".to_owned()));
    }

    #[test]
    fn rejects_invalid_probe_ids() {
        assert!(validate_probe_id("").is_err());
        assert!(validate_probe_id(&"a".repeat(33)).is_err());
        assert!(validate_probe_id("<script>").is_err());
        assert!(validate_probe_id("has space").is_err());
    }
}
