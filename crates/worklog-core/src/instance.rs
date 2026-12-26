//! Pure single-instance ownership state and lock-preservation rules (JWD-089).
//!
//! Zero OS/Tauri dependencies; native mutex and named-pipe adapters live in `src-tauri`.

/// Event emitted to the main window when a duplicate launch routes focus to the primary process.
pub const INSTANCE_FOCUS_EVENT: &str = "worklog-instance-focused";

/// Default instance scope name for production desktop execution.
pub const DEFAULT_INSTANCE_SCOPE: &str = "default";

/// Maximum length for a sanitized instance scope identifier.
pub const MAX_INSTANCE_SCOPE_LEN: usize = 48;

/// Validates and normalizes an instance scope identifier used to derive the OS mutex and pipe names.
pub fn validate_instance_scope(raw: &str) -> Result<String, &'static str> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > MAX_INSTANCE_SCOPE_LEN {
        return Err("Instance scope must be between 1 and 48 characters.");
    }
    if !trimmed
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.')
    {
        return Err("Instance scope may only contain ASCII letters, digits, '.', '-', or '_'.");
    }
    if trimmed.contains("..") {
        return Err("Instance scope must not contain '..'.");
    }
    Ok(trimmed.to_owned())
}

/// Sanitized snapshot of single-instance ownership and lock state (no secrets or user data).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstanceOwnershipSnapshot {
    pub scope: String,
    pub is_primary: bool,
    pub duplicate_launch_count: u64,
    pub locked: bool,
    pub last_focus_preserved_lock: bool,
}

/// Authoritative Rust state tracking primary ownership and duplicate-launch focus routing.
#[derive(Debug, Clone)]
pub struct InstanceOwnershipState {
    scope: String,
    duplicate_launch_count: u64,
    locked: bool,
    last_focus_preserved_lock: bool,
}

impl InstanceOwnershipState {
    pub fn new(scope: String) -> Self {
        Self {
            scope,
            duplicate_launch_count: 0,
            locked: false,
            last_focus_preserved_lock: false,
        }
    }

    pub fn snapshot(&self) -> InstanceOwnershipSnapshot {
        InstanceOwnershipSnapshot {
            scope: self.scope.clone(),
            is_primary: true,
            duplicate_launch_count: self.duplicate_launch_count,
            locked: self.locked,
            last_focus_preserved_lock: self.last_focus_preserved_lock,
        }
    }

    /// Sets lock state explicitly (never called by duplicate-launch routing).
    pub fn set_locked(&mut self, locked: bool) -> InstanceOwnershipSnapshot {
        self.locked = locked;
        self.snapshot()
    }

    /// Records a routed duplicate launch. Focusing a locked app MUST preserve `locked == true`.
    pub fn record_duplicate_focus(&mut self) -> InstanceOwnershipSnapshot {
        self.duplicate_launch_count = self.duplicate_launch_count.saturating_add(1);
        self.last_focus_preserved_lock = self.locked;
        self.snapshot()
    }
}

#[cfg(test)]
mod tests {
    use super::{validate_instance_scope, InstanceOwnershipState, DEFAULT_INSTANCE_SCOPE};

    #[test]
    fn duplicate_focus_increments_and_never_unlocks_locked_app() {
        let mut state = InstanceOwnershipState::new(DEFAULT_INSTANCE_SCOPE.to_owned());
        let initial = state.snapshot();
        assert!(initial.is_primary);
        assert_eq!(initial.duplicate_launch_count, 0);
        assert!(!initial.locked);

        let focused_unlocked = state.record_duplicate_focus();
        assert_eq!(focused_unlocked.duplicate_launch_count, 1);
        assert!(!focused_unlocked.locked);
        assert!(!focused_unlocked.last_focus_preserved_lock);

        let locked = state.set_locked(true);
        assert!(locked.locked);

        let focused_locked = state.record_duplicate_focus();
        assert_eq!(focused_locked.duplicate_launch_count, 2);
        assert!(focused_locked.locked);
        assert!(focused_locked.last_focus_preserved_lock);
    }

    #[test]
    fn instance_scope_validation_rejects_traversal_and_symbols() {
        assert_eq!(
            validate_instance_scope("jwd-089_test.1"),
            Ok("jwd-089_test.1".to_owned())
        );
        assert!(validate_instance_scope("").is_err());
        assert!(validate_instance_scope("../escape").is_err());
        assert!(validate_instance_scope("bad\\pipe").is_err());
        assert!(validate_instance_scope(&"a".repeat(49)).is_err());
    }
}
