//! Provider-neutral local worklog domain entities, value objects, and invariants (JWD-058).
//!
//! Pure portable Rust core: zero Tauri, Windows, SQLite, HTTP, or provider JSON dependencies.

use std::fmt;
use std::num::NonZeroU32;

/// Maximum duration allowed for a single worklog entry (31 days in seconds).
pub const MAX_WORKLOG_DURATION_SECS: u32 = 86_400 * 31;

/// Maximum length for bounded domain identifier strings.
pub const MAX_ID_LEN: usize = 96;

/// Typed validation error for domain entity and value-object invariants.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomainError {
    EmptyValue(&'static str),
    InvalidIdentifier(&'static str),
    InvalidDuration(&'static str),
    InvalidTimezone(&'static str),
    DuplicateConnectionBinding,
    StaleApproval,
    MissingDestination,
}

impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyValue(field) => write!(f, "Domain field '{field}' cannot be empty."),
            Self::InvalidIdentifier(field) => {
                write!(f, "Domain identifier '{field}' failed validation.")
            }
            Self::InvalidDuration(reason) => write!(f, "Invalid worklog duration: {reason}"),
            Self::InvalidTimezone(reason) => write!(f, "Invalid timezone: {reason}"),
            Self::DuplicateConnectionBinding => {
                write!(
                    f,
                    "Connection duplicates an existing (provider, resource, verified_user) binding."
                )
            }
            Self::StaleApproval => {
                write!(
                    f,
                    "Approval does not match the current entry revision or target."
                )
            }
            Self::MissingDestination => {
                write!(f, "Entry has no bound external destination.")
            }
        }
    }
}

fn validate_id(field: &'static str, raw: &str) -> Result<String, DomainError> {
    if raw.is_empty() || raw.len() > MAX_ID_LEN {
        return Err(DomainError::InvalidIdentifier(field));
    }
    if !raw
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b':'))
    {
        return Err(DomainError::InvalidIdentifier(field));
    }
    Ok(raw.to_owned())
}

macro_rules! define_id {
    ($name:ident, $field:literal) => {
        #[derive(Debug, Clone, PartialEq, Eq, Hash)]
        pub struct $name(String);

        impl $name {
            pub fn new(raw: &str) -> Result<Self, DomainError> {
                Ok(Self(validate_id($field, raw)?))
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }
    };
}

define_id!(ProfileId, "profile_id");
define_id!(ProjectId, "project_id");
define_id!(TaskId, "task_id");
define_id!(WorklogId, "worklog_id");
define_id!(ConnectionId, "connection_id");
define_id!(OperationId, "operation_id");
define_id!(AttemptId, "attempt_id");
define_id!(ReceiptId, "receipt_id");
define_id!(CredentialRef, "credential_ref");

/// Monotonic connection generation invalidated on disconnect or erasure (FR-034, FR-035).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ConnectionGeneration(u64);

impl ConnectionGeneration {
    pub const fn initial() -> Self {
        Self(1)
    }

    pub const fn next(self) -> Self {
        Self(self.0.saturating_add(1))
    }

    pub const fn value(self) -> u64 {
        self.0
    }
}

/// Monotonic revision of a local worklog draft; any edit invalidates prior approval (FR-026).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EntryRevision(u64);

impl EntryRevision {
    pub const fn initial() -> Self {
        Self(1)
    }

    pub const fn next(self) -> Self {
        Self(self.0.saturating_add(1))
    }

    pub const fn value(self) -> u64 {
        self.0
    }
}

/// Strictly positive, bounded integer duration in seconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CheckedDurationSecs(NonZeroU32);

impl CheckedDurationSecs {
    pub fn new(seconds: u32) -> Result<Self, DomainError> {
        if seconds > MAX_WORKLOG_DURATION_SECS {
            return Err(DomainError::InvalidDuration(
                "duration exceeds maximum single-entry bound",
            ));
        }
        NonZeroU32::new(seconds)
            .map(Self)
            .ok_or(DomainError::InvalidDuration("duration must be positive"))
    }

    pub const fn get(self) -> u32 {
        self.0.get()
    }
}

/// Durable UTC instant paired with an IANA timezone identifier (e.g. `Asia/Colombo`, `UTC`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZonedStartInstant {
    pub utc_epoch_secs: i64,
    pub iana_timezone: String,
}

impl ZonedStartInstant {
    pub fn new(utc_epoch_secs: i64, iana_timezone: &str) -> Result<Self, DomainError> {
        if iana_timezone.is_empty()
            || iana_timezone.len() > 64
            || !iana_timezone
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'/' | b'_' | b'-' | b'+'))
        {
            return Err(DomainError::InvalidTimezone(
                "timezone must be a bounded ASCII IANA identifier",
            ));
        }
        Ok(Self {
            utc_epoch_secs,
            iana_timezone: iana_timezone.to_owned(),
        })
    }
}

/// Single device-local personal profile (FR-021).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalProfile {
    pub id: ProfileId,
    pub display_name: String,
    pub created_at_utc: i64,
    pub app_lock_enabled: bool,
}

/// Provider-independent local project grouping tasks (FR-023).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalProject {
    pub id: ProjectId,
    pub profile_id: ProfileId,
    pub name: String,
    pub archived: bool,
}

/// Provider-independent local task under a local project (FR-023).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalTask {
    pub id: TaskId,
    pub project_id: ProjectId,
    pub name: String,
    pub archived: bool,
}

/// Isolated provider connection storing only a safe `CredentialRef` — never raw tokens (FR-027).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderConnection {
    pub id: ConnectionId,
    pub profile_id: ProfileId,
    pub provider_kind: String,
    pub resource_uri: String,
    pub verified_user_id: String,
    pub display_name: String,
    pub credential_ref: CredentialRef,
    pub generation: ConnectionGeneration,
}

impl ProviderConnection {
    /// Returns true if two connections bind the same `(provider, resource, verified_user)`.
    pub fn same_binding(&self, other: &Self) -> bool {
        self.provider_kind
            .eq_ignore_ascii_case(&other.provider_kind)
            && self
                .resource_uri
                .trim_end_matches('/')
                .eq_ignore_ascii_case(other.resource_uri.trim_end_matches('/'))
            && self.verified_user_id == other.verified_user_id
    }
}

/// Connection-scoped external work item / worklog target (FR-027, FR-029).
/// `connection_id` distinguishes identical remote IDs across different accounts/providers.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ExternalTargetRef {
    pub connection_id: ConnectionId,
    pub provider_kind: String,
    pub remote_item_id: String,
    pub remote_worklog_id: Option<String>,
}

impl ExternalTargetRef {
    pub fn new(
        connection_id: ConnectionId,
        provider_kind: &str,
        remote_item_id: &str,
        remote_worklog_id: Option<&str>,
    ) -> Result<Self, DomainError> {
        if provider_kind.trim().is_empty() {
            return Err(DomainError::EmptyValue("provider_kind"));
        }
        if remote_item_id.trim().is_empty() {
            return Err(DomainError::EmptyValue("remote_item_id"));
        }
        let remote_worklog = match remote_worklog_id {
            Some(id) if id.trim().is_empty() => {
                return Err(DomainError::EmptyValue("remote_worklog_id"))
            }
            Some(id) => Some(id.to_owned()),
            None => None,
        };
        Ok(Self {
            connection_id,
            provider_kind: provider_kind.to_owned(),
            remote_item_id: remote_item_id.to_owned(),
            remote_worklog_id: remote_worklog,
        })
    }
}

/// Lifecycle state of an active local unpublished worklog draft.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorklogDraftState {
    LocalOnly,
    Staged,
    HeldAfterRestore,
    NeedsChecking,
    Conflict,
    Rejected,
}

/// Durable local unpublished worklog draft (FR-023, FR-024, FR-029, FR-037).
/// May omit project, task, and external destination; allows at most one `destination`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalWorklogDraft {
    pub id: WorklogId,
    pub profile_id: ProfileId,
    pub project_id: Option<ProjectId>,
    pub task_id: Option<TaskId>,
    pub destination: Option<ExternalTargetRef>,
    pub started_at: ZonedStartInstant,
    pub duration: CheckedDurationSecs,
    pub description: String,
    pub revision: EntryRevision,
    pub state: WorklogDraftState,
}

impl LocalWorklogDraft {
    pub fn new_local(
        id: WorklogId,
        profile_id: ProfileId,
        started_at: ZonedStartInstant,
        duration: CheckedDurationSecs,
        description: String,
    ) -> Self {
        Self {
            id,
            profile_id,
            project_id: None,
            task_id: None,
            destination: None,
            started_at,
            duration,
            description,
            revision: EntryRevision::initial(),
            state: WorklogDraftState::LocalOnly,
        }
    }

    /// Binds or replaces the single allowed external destination and advances revision.
    pub fn bind_destination(&mut self, target: ExternalTargetRef) {
        self.destination = Some(target);
        self.revision = self.revision.next();
    }

    /// Updates draft duration/description and advances revision (invalidating prior approval).
    pub fn edit_content(&mut self, duration: CheckedDurationSecs, description: String) {
        self.duration = duration;
        self.description = description;
        self.revision = self.revision.next();
    }
}

/// Kind of pending external mutation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingChangeKind {
    Create,
    Update,
    Delete,
    Split,
}

/// Explicit per-entry user confirmation bound to exact revision, attempt, and connection (FR-026).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfirmationBinding {
    pub worklog_id: WorklogId,
    pub entry_revision: EntryRevision,
    pub attempt_id: AttemptId,
    pub connection_id: ConnectionId,
    pub target_summary: String,
}

impl ConfirmationBinding {
    /// Verifies that this approval still matches the draft's exact ID, revision, and connection.
    pub fn verify_against(&self, draft: &LocalWorklogDraft) -> Result<(), DomainError> {
        let dest = draft
            .destination
            .as_ref()
            .ok_or(DomainError::MissingDestination)?;
        if self.worklog_id == draft.id
            && self.entry_revision == draft.revision
            && self.connection_id == dest.connection_id
        {
            Ok(())
        } else {
            Err(DomainError::StaleApproval)
        }
    }
}

/// Durable active pending change awaiting explicit user approval or reconciliation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingChange {
    pub worklog_id: WorklogId,
    pub entry_revision: EntryRevision,
    pub kind: PendingChangeKind,
    pub confirmation: Option<ConfirmationBinding>,
}

/// Authoritative publication operation states; `Unknown` maps to UI `Needs checking` (FR-040).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationState {
    Prepared,
    Sending,
    Confirmed,
    Rejected,
    Unknown,
}

/// Atomic durable publication claim owned before network send (FR-042).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicationOperation {
    pub operation_id: OperationId,
    pub attempt_id: AttemptId,
    pub worklog_id: WorklogId,
    pub entry_revision: EntryRevision,
    pub target: ExternalTargetRef,
    pub kind: PendingChangeKind,
    pub state: OperationState,
}

/// Outcome recorded on a durable minimal publication receipt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReceiptOutcome {
    Confirmed,
    ReconciledExisting,
}

/// Minimal durable confirmation receipt (FR-037).
/// Retains `original_local_id` as a value after full draft deletion; stores ZERO duration,
/// description, or raw provider JSON, and is never counted in worklog totals.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicationReceipt {
    pub receipt_id: ReceiptId,
    pub operation_id: OperationId,
    pub original_local_id: WorklogId,
    pub connection_id: ConnectionId,
    pub remote_worklog_id: Option<String>,
    pub kind: PendingChangeKind,
    pub outcome: ReceiptOutcome,
    pub recorded_at_utc: i64,
}

/// Independent association linking a remote worklog identity to local project/task metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExternalAssociation {
    pub connection_id: ConnectionId,
    pub remote_worklog_id: String,
    pub project_id: Option<ProjectId>,
    pub task_id: Option<TaskId>,
}

#[cfg(test)]
mod tests {
    use super::{
        AttemptId, CheckedDurationSecs, ConfirmationBinding, ConnectionGeneration, ConnectionId,
        CredentialRef, DomainError, ExternalTargetRef, LocalWorklogDraft, OperationId,
        PendingChangeKind, ProfileId, ProviderConnection, PublicationReceipt, ReceiptId,
        ReceiptOutcome, WorklogDraftState, WorklogId, ZonedStartInstant,
    };

    #[test]
    fn unassigned_local_worklog_omits_project_task_and_external_target() {
        let id = WorklogId::new("wls-local-001");
        let profile = ProfileId::new("profile-default");
        let started = ZonedStartInstant::new(1_766_600_000, "Asia/Colombo");
        let dur = CheckedDurationSecs::new(1800);
        assert!(id.is_ok() && profile.is_ok() && started.is_ok() && dur.is_ok());
        if let (Ok(id), Ok(profile), Ok(started), Ok(dur)) = (id, profile, started, dur) {
            let draft = LocalWorklogDraft::new_local(
                id.clone(),
                profile,
                started,
                dur,
                "Offline planning note".to_owned(),
            );
            assert_eq!(draft.id, id);
            assert!(draft.project_id.is_none());
            assert!(draft.task_id.is_none());
            assert!(draft.destination.is_none());
            assert_eq!(draft.state, WorklogDraftState::LocalOnly);
            assert_eq!(draft.revision.value(), 1);
        }
    }

    #[test]
    fn two_providers_with_colliding_remote_ids_remain_distinct_by_connection_id() {
        let conn_jira = ConnectionId::new("conn-jira-a");
        let conn_alt = ConnectionId::new("conn-synth-b");
        assert!(conn_jira.is_ok() && conn_alt.is_ok());
        if let (Ok(conn_jira), Ok(conn_alt)) = (conn_jira, conn_alt) {
            let target_a = ExternalTargetRef::new(conn_jira, "jira-cloud", "ITEM-42", Some("9001"));
            let target_b =
                ExternalTargetRef::new(conn_alt, "synthetic-tracker", "ITEM-42", Some("9001"));
            assert!(target_a.is_ok() && target_b.is_ok());
            if let (Ok(a), Ok(b)) = (target_a, target_b) {
                assert_ne!(a, b);
                assert_eq!(a.remote_item_id, b.remote_item_id);
                assert_eq!(a.remote_worklog_id, b.remote_worklog_id);
                assert_ne!(a.connection_id, b.connection_id);
            }
        }
    }

    #[test]
    fn editing_or_rebinding_draft_invalidates_prior_confirmation() {
        let id = WorklogId::new("wls-local-002");
        let profile = ProfileId::new("profile-default");
        let conn = ConnectionId::new("conn-jira-a");
        let attempt = AttemptId::new("attempt-1");
        let started = ZonedStartInstant::new(1_766_600_000, "UTC");
        let dur1 = CheckedDurationSecs::new(900);
        let dur2 = CheckedDurationSecs::new(1200);
        if let (Ok(id), Ok(profile), Ok(conn), Ok(attempt), Ok(started), Ok(dur1), Ok(dur2)) =
            (id, profile, conn, attempt, started, dur1, dur2)
        {
            let mut draft =
                LocalWorklogDraft::new_local(id.clone(), profile, started, dur1, "Draft".into());
            if let Ok(target) = ExternalTargetRef::new(conn.clone(), "jira-cloud", "SYNTH-10", None)
            {
                draft.bind_destination(target);
            }
            let approval = ConfirmationBinding {
                worklog_id: id,
                entry_revision: draft.revision,
                attempt_id: attempt,
                connection_id: conn,
                target_summary: "SYNTH-10 (15m)".to_owned(),
            };
            assert_eq!(approval.verify_against(&draft), Ok(()));

            // Any subsequent edit bumps revision and invalidates prior approval.
            draft.edit_content(dur2, "Edited draft".to_owned());
            assert_eq!(
                approval.verify_against(&draft),
                Err(DomainError::StaleApproval)
            );
        }
    }

    #[test]
    fn duplicate_connection_binding_is_detected_without_storing_tokens() {
        if let (Ok(p), Ok(c1), Ok(c2), Ok(r1), Ok(r2)) = (
            ProfileId::new("profile-default"),
            ConnectionId::new("conn-1"),
            ConnectionId::new("conn-2"),
            CredentialRef::new("wls.conn.1"),
            CredentialRef::new("wls.conn.2"),
        ) {
            let a = ProviderConnection {
                id: c1,
                profile_id: p.clone(),
                provider_kind: "jira-cloud".to_owned(),
                resource_uri: "https://synth-a.atlassian.net/".to_owned(),
                verified_user_id: "acct-123".to_owned(),
                display_name: "Work A".to_owned(),
                credential_ref: r1,
                generation: ConnectionGeneration::initial(),
            };
            let b = ProviderConnection {
                id: c2,
                profile_id: p,
                provider_kind: "JIRA-CLOUD".to_owned(),
                resource_uri: "https://synth-a.atlassian.net".to_owned(),
                verified_user_id: "acct-123".to_owned(),
                display_name: "Work A Duplicate".to_owned(),
                credential_ref: r2,
                generation: ConnectionGeneration::initial(),
            };
            assert!(a.same_binding(&b));
        }
    }

    #[test]
    fn duration_rejects_zero_and_receipt_keeps_original_local_id_only() {
        assert!(CheckedDurationSecs::new(0).is_err());
        if let (Ok(rid), Ok(oid), Ok(wid), Ok(cid)) = (
            ReceiptId::new("rcpt-1"),
            OperationId::new("op-1"),
            WorklogId::new("wls-deleted-draft-1"),
            ConnectionId::new("conn-a"),
        ) {
            let receipt = PublicationReceipt {
                receipt_id: rid,
                operation_id: oid,
                original_local_id: wid.clone(),
                connection_id: cid,
                remote_worklog_id: Some("555".to_owned()),
                kind: PendingChangeKind::Create,
                outcome: ReceiptOutcome::Confirmed,
                recorded_at_utc: 1_766_601_000,
            };
            assert_eq!(receipt.original_local_id, wid);
        }
    }
}
