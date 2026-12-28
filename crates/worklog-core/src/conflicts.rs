//! Preflight baseline comparison, conflict detection, and reference remaining-estimate
//! calculation for staged remote worklog edits (JWD-067, JWD-021).
//!
//! Pure portable Rust core: zero SQLite, HTTP, or Tauri dependencies.
//! Note on remote race window: Jira Cloud REST v3 worklog PUT/DELETE endpoints do not
//! provide atomic compare-and-swap headers, so a brief race remains between the fresh
//! preflight GET and the subsequent PUT/DELETE; this is explicitly documented per JWD-067.

use crate::provider::RemoteWorklogItem;

/// Provider baseline snapshot stored only while a pending update/delete is unresolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorklogBaseline {
    pub remote_worklog_id: String,
    pub item_key: String,
    pub started_utc: String,
    pub duration_secs: u32,
    pub description: String,
}

/// Bounded conflict classification produced by preflight baseline comparison (JWD-067).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictKind {
    RemoteModified,
    RemoteDeleted,
}

impl ConflictKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::RemoteModified => "remote_modified",
            Self::RemoteDeleted => "remote_deleted",
        }
    }
}

/// Bounded conflict payload keeping base, local desired, and latest remote representations separate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreflightConflict {
    pub kind: ConflictKind,
    pub summary: String,
    pub base: WorklogBaseline,
    pub local_desired: WorklogBaseline,
    pub latest_remote: Option<WorklogBaseline>,
}

/// Compares the captured baseline against the latest fetched remote worklog snapshot.
/// Blocks mutation with a bounded `PreflightConflict` if the remote record was deleted or modified.
pub fn preflight_compare_worklog(
    base: &WorklogBaseline,
    local_desired: &WorklogBaseline,
    latest_remote: Option<&RemoteWorklogItem>,
) -> Result<(), Box<PreflightConflict>> {
    let Some(remote) = latest_remote else {
        return Err(Box::new(PreflightConflict {
            kind: ConflictKind::RemoteDeleted,
            summary: format!(
                "Remote worklog {} on {} was not found during preflight; concurrent deletion or permission change detected.",
                base.remote_worklog_id, base.item_key
            ),
            base: base.clone(),
            local_desired: local_desired.clone(),
            latest_remote: None,
        }));
    };

    let remote_snap = WorklogBaseline {
        remote_worklog_id: remote.remote_worklog_id.clone(),
        item_key: remote.item_key.clone(),
        started_utc: remote.started_utc.clone(),
        duration_secs: remote.duration_secs,
        description: remote.description.clone(),
    };

    if remote.duration_secs != base.duration_secs
        || remote.started_utc.trim() != base.started_utc.trim()
        || remote.description.trim() != base.description.trim()
    {
        return Err(Box::new(PreflightConflict {
            kind: ConflictKind::RemoteModified,
            summary: format!(
                "Remote worklog {} on {} changed since staging (base {}s vs remote {}s).",
                base.remote_worklog_id, base.item_key, base.duration_secs, remote.duration_secs
            ),
            base: base.clone(),
            local_desired: local_desired.clone(),
            latest_remote: Some(remote_snap),
        }));
    }

    Ok(())
}

/// Computes the reference remaining-estimate formula at send time using fresh Jira totals (JWD-021):
/// `new_remaining = max(0, current_remaining - (new_duration - old_duration))`.
/// Returns `None` if Jira reported no remaining estimate (caller falls back to `adjustEstimate=auto`).
pub fn compute_reference_remaining_estimate(
    current_remaining_secs: Option<u64>,
    old_duration_secs: u32,
    new_duration_secs: u32,
) -> Option<u64> {
    let current = current_remaining_secs?;
    let delta = i64::from(new_duration_secs) - i64::from(old_duration_secs);
    let adjusted = (current as i64).saturating_sub(delta).max(0) as u64;
    Some(adjusted)
}

/// Validates two positive split parts summing exactly to `source_duration_secs` (JWD-024).
pub fn validate_split_durations(
    source_duration_secs: u32,
    part1_secs: u32,
    part2_secs: u32,
) -> Result<(), String> {
    if part1_secs == 0 || part2_secs == 0 {
        return Err("Both split parts must have a positive duration (> 0 seconds).".to_owned());
    }
    if part1_secs.checked_add(part2_secs) != Some(source_duration_secs) {
        return Err(format!(
            "Split parts ({part1_secs}s + {part2_secs}s) must sum exactly to the source duration ({source_duration_secs}s)."
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        compute_reference_remaining_estimate, preflight_compare_worklog, validate_split_durations,
        ConflictKind, WorklogBaseline,
    };
    use crate::provider::RemoteWorklogItem;

    fn mk_base() -> WorklogBaseline {
        WorklogBaseline {
            remote_worklog_id: "wl-10".to_owned(),
            item_key: "WLS-5".to_owned(),
            started_utc: "2026-12-26T09:00:00.000+0000".to_owned(),
            duration_secs: 1800,
            description: "Original note".to_owned(),
        }
    }

    #[test]
    fn preflight_allows_matching_baseline_and_blocks_concurrent_edit_or_delete() {
        let base = mk_base();
        let mut desired = base.clone();
        desired.duration_secs = 2700;

        let matching_remote = RemoteWorklogItem {
            remote_worklog_id: "wl-10".to_owned(),
            item_key: "WLS-5".to_owned(),
            author_id: "acct-1".to_owned(),
            started_utc: "2026-12-26T09:00:00.000+0000".to_owned(),
            duration_secs: 1800,
            description: "Original note".to_owned(),
        };
        assert!(preflight_compare_worklog(&base, &desired, Some(&matching_remote)).is_ok());

        // Remote modified concurrently
        let mut modified = matching_remote.clone();
        modified.duration_secs = 3600;
        let err_mod = preflight_compare_worklog(&base, &desired, Some(&modified));
        assert!(matches!(
            err_mod,
            Err(ref c) if c.kind == ConflictKind::RemoteModified
                && c.base.duration_secs == 1800
                && c.local_desired.duration_secs == 2700
                && c.latest_remote.as_ref().map(|r| r.duration_secs) == Some(3600)
        ));

        // Remote deleted concurrently
        let err_del = preflight_compare_worklog(&base, &desired, None);
        assert!(matches!(
            err_del,
            Err(ref c) if c.kind == ConflictKind::RemoteDeleted && c.latest_remote.is_none()
        ));
    }

    #[test]
    fn reference_remaining_estimate_formula_clamps_at_zero_and_handles_reductions() {
        // Increasing logged time by 30m (1800 -> 3600) reduces 1h remaining to 30m
        assert_eq!(
            compute_reference_remaining_estimate(Some(3600), 1800, 3600),
            Some(1800)
        );
        // Increasing logged time beyond remaining clamps at 0
        assert_eq!(
            compute_reference_remaining_estimate(Some(600), 1800, 3600),
            Some(0)
        );
        // Decreasing logged time by 15m (1800 -> 900) increases 30m remaining to 45m
        assert_eq!(
            compute_reference_remaining_estimate(Some(1800), 1800, 900),
            Some(2700)
        );
        // Missing estimate stays None
        assert_eq!(compute_reference_remaining_estimate(None, 1800, 3600), None);
    }

    #[test]
    fn split_validation_requires_two_positive_parts_summing_to_source() {
        assert!(validate_split_durations(3600, 1800, 1800).is_ok());
        assert!(validate_split_durations(3600, 0, 3600).is_err());
        assert!(validate_split_durations(3600, 3600, 0).is_err());
        assert!(validate_split_durations(3600, 1800, 1200).is_err());
        assert!(validate_split_durations(3600, u32::MAX, 1).is_err());
    }
}
