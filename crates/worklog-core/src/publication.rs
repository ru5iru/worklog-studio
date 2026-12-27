//! Pure per-entry publication approval hashing, minimal receipt records, and
//! evidence-based Needs-checking reconciliation rules (JWD-064, JWD-013, JWD-065, JWD-091).
//!
//! Zero SQLite, HTTP, or Tauri dependencies.

use crate::provider::RemoteWorklogItem;

/// Durable minimal confirmation receipt (NO published duration, description, or provider JSON; FR-037).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicationReceiptRecord {
    pub operation_id: String,
    pub original_local_id: String,
    pub connection_id: String,
    pub remote_worklog_id: String,
    pub outcome: String,
    pub confirmed_at_utc: String,
}

/// Durable unresolved/pending publication operation metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingOperationSummary {
    pub operation_id: String,
    pub change_id: String,
    pub local_id: String,
    pub connection_id: String,
    pub target_issue_key: String,
    pub bound_revision: i64,
    pub state: String,
    pub created_at_utc: String,
}

/// Computes a deterministic 64-bit FNV-1a hex approval hash binding exact draft identity,
/// revision, destination connection, target issue key, UTC start, duration, and description.
/// Any edit or destination change invalidates prior approval (FR-025, FR-026, JWD-013, JWD-065).
pub fn compute_approval_hash(
    local_id: &str,
    revision: i64,
    connection_id: &str,
    target_issue_key: &str,
    start_utc: &str,
    duration_secs: u32,
    description: &str,
) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let prime: u64 = 0x0000_0100_0000_01b3;
    let payload = format!(
        "v1|{local_id}|{revision}|{connection_id}|{target_issue_key}|{start_utc}|{duration_secs}|{description}"
    );
    for b in payload.as_bytes() {
        hash ^= u64::from(*b);
        hash = hash.wrapping_mul(prime);
    }
    format!("wls-appr-{hash:016x}")
}

/// Formats the optional operation correlation marker used for strong evidence matching
/// during Needs-checking reconciliation (`[wls-op:<operation_id>]`).
pub fn format_operation_marker(operation_id: &str) -> String {
    format!("[wls-op:{operation_id}]")
}

/// Result of inspecting bounded recent remote worklogs in memory for an uncertain operation (JWD-091).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReconciliationMatch {
    /// Strong evidence found via explicit operation marker or known remote ID.
    StrongEvidence {
        remote_worklog_id: String,
        evidence_reason: &'static str,
    },
    /// Ambiguous or absent evidence — MUST stay held in Needs checking; never auto-link by similarity!
    InsufficientEvidence { candidate_count: usize },
}

/// Evaluates bounded remote candidates in memory for a `Needs checking` operation.
/// Matches ONLY on known `remote_worklog_id` or exact `[wls-op:<operation_id>]` marker —
/// NEVER auto-links by description/time/duration similarity alone (JWD-091, FR-040).
pub fn evaluate_reconciliation_candidates(
    operation_id: &str,
    known_remote_id: Option<&str>,
    candidates: &[RemoteWorklogItem],
) -> ReconciliationMatch {
    if let Some(known_id) = known_remote_id.map(str::trim).filter(|s| !s.is_empty()) {
        if let Some(found) = candidates.iter().find(|c| c.remote_worklog_id == known_id) {
            return ReconciliationMatch::StrongEvidence {
                remote_worklog_id: found.remote_worklog_id.clone(),
                evidence_reason: "Matched verified known remote_worklog_id.",
            };
        }
    }

    let marker = format_operation_marker(operation_id);
    let marker_matches: Vec<&RemoteWorklogItem> = candidates
        .iter()
        .filter(|c| c.description.contains(&marker))
        .collect();
    if marker_matches.len() == 1 {
        return ReconciliationMatch::StrongEvidence {
            remote_worklog_id: marker_matches[0].remote_worklog_id.clone(),
            evidence_reason: "Matched unique provider operation correlation marker.",
        };
    }

    ReconciliationMatch::InsufficientEvidence {
        candidate_count: candidates.len(),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        compute_approval_hash, evaluate_reconciliation_candidates, format_operation_marker,
        ReconciliationMatch,
    };
    use crate::provider::RemoteWorklogItem;

    #[test]
    fn approval_hash_changes_on_any_revision_destination_or_content_edit() {
        let h1 = compute_approval_hash(
            "w1",
            1,
            "c1",
            "WLS-10",
            "2026-12-26T09:00:00Z",
            1800,
            "desc",
        );
        let h2 = compute_approval_hash(
            "w1",
            2,
            "c1",
            "WLS-10",
            "2026-12-26T09:00:00Z",
            1800,
            "desc",
        );
        let h3 = compute_approval_hash(
            "w1",
            1,
            "c1",
            "WLS-11",
            "2026-12-26T09:00:00Z",
            1800,
            "desc",
        );
        let h4 = compute_approval_hash(
            "w1",
            1,
            "c1",
            "WLS-10",
            "2026-12-26T09:00:00Z",
            3600,
            "desc",
        );
        assert_ne!(h1, h2);
        assert_ne!(h1, h3);
        assert_ne!(h1, h4);
    }

    #[test]
    fn reconciliation_matches_strong_evidence_only_never_similarity_alone() {
        let similar_only = vec![RemoteWorklogItem {
            remote_worklog_id: "9001".to_owned(),
            item_key: "WLS-10".to_owned(),
            author_id: "acct-1".to_owned(),
            started_utc: "2026-12-26T09:00:00Z".to_owned(),
            duration_secs: 1800,
            description: "Exact same text without marker".to_owned(),
        }];
        assert_eq!(
            evaluate_reconciliation_candidates("op-1", None, &similar_only),
            ReconciliationMatch::InsufficientEvidence { candidate_count: 1 }
        );

        let with_marker = vec![RemoteWorklogItem {
            remote_worklog_id: "9002".to_owned(),
            item_key: "WLS-10".to_owned(),
            author_id: "acct-1".to_owned(),
            started_utc: "2026-12-26T09:00:00Z".to_owned(),
            duration_secs: 1800,
            description: format!("Work done {}", format_operation_marker("op-1")),
        }];
        assert!(matches!(
            evaluate_reconciliation_candidates("op-1", None, &with_marker),
            ReconciliationMatch::StrongEvidence { ref remote_worklog_id, .. } if remote_worklog_id == "9002"
        ));
    }
}
