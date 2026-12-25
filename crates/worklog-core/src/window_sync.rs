//! Core-owned diagnostic sequence state for two-window lifecycle verification (JWD-004).

use crate::ALLOWED_MAIN_WINDOW;

/// Window label for the secondary diagnostic window.
pub const CHILD_DIAGNOSTIC_WINDOW: &str = "diagnostic-child";

/// Event name emitted by Rust whenever shared diagnostic sequence state changes.
pub const DIAGNOSTIC_SEQUENCE_EVENT: &str = "diagnostic://sequence-updated";

/// Validates that an invoking window is either the main window or the diagnostic child window.
pub fn validate_sequence_window(window_label: &str) -> Result<(), &'static str> {
    if window_label == ALLOWED_MAIN_WINDOW || window_label == CHILD_DIAGNOSTIC_WINDOW {
        Ok(())
    } else {
        Err("Window is not authorized to access diagnostic sequence state.")
    }
}

/// Immutable snapshot of Rust-owned diagnostic sequence and child lifecycle counters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SequenceSnapshot {
    pub sequence: u64,
    pub last_updated_by: String,
    pub child_open_count: u64,
    pub child_close_count: u64,
    pub child_is_open: bool,
}

/// Authoritative Rust-owned diagnostic state shared across windows without browser globals.
#[derive(Debug)]
pub struct DiagnosticSequenceState {
    sequence: u64,
    last_updated_by: String,
    child_open_count: u64,
    child_close_count: u64,
    child_is_open: bool,
}

impl Default for DiagnosticSequenceState {
    fn default() -> Self {
        Self {
            sequence: 0,
            last_updated_by: "rust-init".to_owned(),
            child_open_count: 0,
            child_close_count: 0,
            child_is_open: false,
        }
    }
}

impl DiagnosticSequenceState {
    pub fn snapshot(&self) -> SequenceSnapshot {
        SequenceSnapshot {
            sequence: self.sequence,
            last_updated_by: self.last_updated_by.clone(),
            child_open_count: self.child_open_count,
            child_close_count: self.child_close_count,
            child_is_open: self.child_is_open,
        }
    }

    pub fn increment(&mut self, window_label: &str) -> Result<SequenceSnapshot, &'static str> {
        validate_sequence_window(window_label)?;
        self.sequence = self.sequence.saturating_add(1);
        self.last_updated_by = window_label.to_owned();
        Ok(self.snapshot())
    }

    pub fn record_child_opened(&mut self) -> SequenceSnapshot {
        self.child_open_count = self.child_open_count.saturating_add(1);
        self.child_is_open = true;
        self.snapshot()
    }

    pub fn record_child_closed(&mut self) -> SequenceSnapshot {
        self.child_close_count = self.child_close_count.saturating_add(1);
        self.child_is_open = false;
        self.snapshot()
    }
}

#[cfg(test)]
mod tests {
    use super::{validate_sequence_window, DiagnosticSequenceState, CHILD_DIAGNOSTIC_WINDOW};
    use crate::ALLOWED_MAIN_WINDOW;

    #[test]
    fn sequence_advances_from_both_authorized_windows() {
        let mut state = DiagnosticSequenceState::default();
        assert_eq!(state.snapshot().sequence, 0);

        let s1 = state.increment(ALLOWED_MAIN_WINDOW);
        assert!(s1.is_ok());
        if let Ok(snap) = s1 {
            assert_eq!(snap.sequence, 1);
            assert_eq!(snap.last_updated_by, ALLOWED_MAIN_WINDOW);
        }

        let s2 = state.increment(CHILD_DIAGNOSTIC_WINDOW);
        assert!(s2.is_ok());
        if let Ok(snap) = s2 {
            assert_eq!(snap.sequence, 2);
            assert_eq!(snap.last_updated_by, CHILD_DIAGNOSTIC_WINDOW);
        }
    }

    #[test]
    fn unauthorized_window_cannot_mutate_sequence() {
        let mut state = DiagnosticSequenceState::default();
        assert!(state.increment("untrusted-popup").is_err());
        assert!(validate_sequence_window("untrusted-popup").is_err());
        assert_eq!(state.snapshot().sequence, 0);
    }

    #[test]
    fn child_open_and_close_counters_track_reopen_lifecycle() {
        let mut state = DiagnosticSequenceState::default();
        let opened = state.record_child_opened();
        assert!(opened.child_is_open);
        assert_eq!(opened.child_open_count, 1);
        assert_eq!(opened.child_close_count, 0);

        let closed = state.record_child_closed();
        assert!(!closed.child_is_open);
        assert_eq!(closed.child_open_count, 1);
        assert_eq!(closed.child_close_count, 1);

        let reopened = state.record_child_opened();
        assert!(reopened.child_is_open);
        assert_eq!(reopened.child_open_count, 2);
    }
}
