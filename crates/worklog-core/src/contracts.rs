//! Bounded command DTOs and stable secret-free error contracts (JWD-006).
//!
//! Pure portable Rust core: zero Tauri, DOM, SQLite, or provider JSON dependencies.

use crate::backup::BackupError;
use crate::credentials::CredentialError;
use crate::domain::{
    CheckedDurationSecs, ConnectionId, DomainError, EntryRevision, OperationId, ProfileId,
    ProjectId, TaskId, WorklogDraftState, WorklogId, ZonedStartInstant,
};
use std::fmt;

/// Maximum length for bounded user-visible names (profiles, projects, tasks).
pub const MAX_NAME_LEN: usize = 120;

/// Maximum length for a single local worklog description.
pub const MAX_DESCRIPTION_LEN: usize = 4_000;

/// Maximum rows returned per paged read request.
pub const MAX_PAGE_LIMIT: u32 = 200;

/// Maximum length for sanitized user-facing error messages.
pub const MAX_ERROR_MESSAGE_LEN: usize = 256;

/// Canonical application result type across all Rust ports and use cases.
pub type AppResult<T> = Result<T, AppError>;

/// Stable, machine-readable error codes matching `docs/INTERFACE_CONTRACTS.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AppErrorCode {
    InvalidInput,
    ProfileLocked,
    NotConnected,
    UnsupportedCapability,
    AuthRejected,
    Forbidden,
    RateLimited,
    IncompleteCollection,
    NetworkUnavailable,
    Conflict,
    OutcomeUnknown,
    StaleRevision,
    StorageUnavailable,
    CredentialStoreUnavailable,
    BackupInvalid,
    BackupPasswordRejected,
    Cancelled,
    InternalError,
}

impl AppErrorCode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::InvalidInput => "INVALID_INPUT",
            Self::ProfileLocked => "PROFILE_LOCKED",
            Self::NotConnected => "NOT_CONNECTED",
            Self::UnsupportedCapability => "UNSUPPORTED_CAPABILITY",
            Self::AuthRejected => "AUTH_REJECTED",
            Self::Forbidden => "FORBIDDEN",
            Self::RateLimited => "RATE_LIMITED",
            Self::IncompleteCollection => "INCOMPLETE_COLLECTION",
            Self::NetworkUnavailable => "NETWORK_UNAVAILABLE",
            Self::Conflict => "CONFLICT",
            Self::OutcomeUnknown => "OUTCOME_UNKNOWN",
            Self::StaleRevision => "STALE_REVISION",
            Self::StorageUnavailable => "STORAGE_UNAVAILABLE",
            Self::CredentialStoreUnavailable => "CREDENTIAL_STORE_UNAVAILABLE",
            Self::BackupInvalid => "BACKUP_INVALID",
            Self::BackupPasswordRejected => "BACKUP_PASSWORD_REJECTED",
            Self::Cancelled => "CANCELLED",
            Self::InternalError => "INTERNAL_ERROR",
        }
    }
}

/// Actionable retry or reconciliation guidance paired with every `AppError`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorGuidance {
    FixInput,
    UnlockProfile,
    Reconnect,
    RetryExplicitly,
    ReconcileBeforeRetry,
    ResolveConflict,
    CheckStorageOrPermissions,
    NoActionRequired,
}

/// Sanitized, bounded application error safe to cross the IPC boundary.
/// Never carries raw upstream HTTP bodies, tokens, or passwords.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppError {
    pub code: AppErrorCode,
    pub guidance: ErrorGuidance,
    pub message: String,
    pub operation_id: Option<OperationId>,
}

fn sanitize_error_message(raw: &str) -> String {
    let lower = raw.to_ascii_lowercase();
    if lower.contains("bearer ")
        || lower.contains("basic ")
        || lower.contains("authorization:")
        || lower.contains("wls-synthetic-")
    {
        return "Operation failed (sensitive details redacted).".to_owned();
    }
    let single_line: String = raw
        .chars()
        .map(|c| if c == '\r' || c == '\n' { ' ' } else { c })
        .take(MAX_ERROR_MESSAGE_LEN)
        .collect();
    let trimmed = single_line.trim();
    if trimmed.is_empty() {
        "Operation failed.".to_owned()
    } else {
        trimmed.to_owned()
    }
}

impl AppError {
    pub fn new(
        code: AppErrorCode,
        guidance: ErrorGuidance,
        message: impl AsRef<str>,
        operation_id: Option<OperationId>,
    ) -> Self {
        Self {
            code,
            guidance,
            message: sanitize_error_message(message.as_ref()),
            operation_id,
        }
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}", self.code.as_str(), self.message)
    }
}

impl From<DomainError> for AppError {
    fn from(err: DomainError) -> Self {
        match err {
            DomainError::StaleApproval => Self::new(
                AppErrorCode::StaleRevision,
                ErrorGuidance::RetryExplicitly,
                err.to_string(),
                None,
            ),
            DomainError::DuplicateConnectionBinding => Self::new(
                AppErrorCode::Conflict,
                ErrorGuidance::ResolveConflict,
                err.to_string(),
                None,
            ),
            _ => Self::new(
                AppErrorCode::InvalidInput,
                ErrorGuidance::FixInput,
                err.to_string(),
                None,
            ),
        }
    }
}

impl From<CredentialError> for AppError {
    fn from(err: CredentialError) -> Self {
        match err {
            CredentialError::InvalidKey(_) => Self::new(
                AppErrorCode::InvalidInput,
                ErrorGuidance::FixInput,
                err.to_string(),
                None,
            ),
            CredentialError::NotFound => Self::new(
                AppErrorCode::NotConnected,
                ErrorGuidance::Reconnect,
                err.to_string(),
                None,
            ),
            CredentialError::StoreUnavailable(_) | CredentialError::PlatformFailure(_) => {
                Self::new(
                    AppErrorCode::CredentialStoreUnavailable,
                    ErrorGuidance::CheckStorageOrPermissions,
                    err.to_string(),
                    None,
                )
            }
        }
    }
}

impl From<BackupError> for AppError {
    fn from(err: BackupError) -> Self {
        match err {
            BackupError::InvalidInput(_) | BackupError::ForbiddenSecretInPayload(_) => Self::new(
                AppErrorCode::BackupInvalid,
                ErrorGuidance::FixInput,
                err.to_string(),
                None,
            ),
            BackupError::KeyUnavailable(_) => Self::new(
                AppErrorCode::CredentialStoreUnavailable,
                ErrorGuidance::CheckStorageOrPermissions,
                err.to_string(),
                None,
            ),
            BackupError::WrongPasswordOrCorrupted => Self::new(
                AppErrorCode::BackupPasswordRejected,
                ErrorGuidance::FixInput,
                err.to_string(),
                None,
            ),
            BackupError::IoFailure(_) => Self::new(
                AppErrorCode::StorageUnavailable,
                ErrorGuidance::CheckStorageOrPermissions,
                err.to_string(),
                None,
            ),
        }
    }
}

/// Bounded command request for creating a local offline worklog draft.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateLocalWorklogRequest {
    pub profile_id: ProfileId,
    pub project_id: Option<ProjectId>,
    pub task_id: Option<TaskId>,
    pub started_at: ZonedStartInstant,
    pub duration: CheckedDurationSecs,
    pub description: String,
}

impl CreateLocalWorklogRequest {
    pub fn validate(&self) -> AppResult<()> {
        if self.description.len() > MAX_DESCRIPTION_LEN {
            return Err(AppError::new(
                AppErrorCode::InvalidInput,
                ErrorGuidance::FixInput,
                "Worklog description exceeds maximum length.",
                None,
            ));
        }
        Ok(())
    }
}

/// Bounded paging query for listing local worklog drafts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListWorklogsQuery {
    pub profile_id: ProfileId,
    pub limit: u32,
    pub offset: u32,
}

impl ListWorklogsQuery {
    pub fn validate(&self) -> AppResult<()> {
        if self.limit == 0 || self.limit > MAX_PAGE_LIMIT {
            return Err(AppError::new(
                AppErrorCode::InvalidInput,
                ErrorGuidance::FixInput,
                "Query limit must be between 1 and 200.",
                None,
            ));
        }
        Ok(())
    }
}

/// Non-secret presentation summary DTO for a local worklog draft.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorklogSummaryDto {
    pub worklog_id: WorklogId,
    pub project_id: Option<ProjectId>,
    pub task_id: Option<TaskId>,
    pub connection_id: Option<ConnectionId>,
    pub duration_secs: u32,
    pub revision: EntryRevision,
    pub state: WorklogDraftState,
}

/// Safe outcome returned after an explicit per-entry publication attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PublicationOutcomeDto {
    Confirmed {
        operation_id: OperationId,
        remote_worklog_id: Option<String>,
    },
    Rejected {
        operation_id: OperationId,
        error: AppError,
    },
    Conflict {
        operation_id: OperationId,
        guidance: ErrorGuidance,
    },
    NeedsChecking {
        operation_id: OperationId,
        guidance: ErrorGuidance,
    },
}

#[cfg(test)]
mod tests {
    use super::{
        AppError, AppErrorCode, CreateLocalWorklogRequest, ErrorGuidance, ListWorklogsQuery,
        MAX_DESCRIPTION_LEN, MAX_ERROR_MESSAGE_LEN, MAX_PAGE_LIMIT,
    };
    use crate::domain::{CheckedDurationSecs, DomainError, ProfileId, ZonedStartInstant};

    #[test]
    fn error_sanitizes_secret_headers_and_bounds_length() {
        let err = AppError::new(
            AppErrorCode::AuthRejected,
            ErrorGuidance::Reconnect,
            "Upstream rejected Authorization: Bearer secret-token-value",
            None,
        );
        assert_eq!(err.code.as_str(), "AUTH_REJECTED");
        assert!(!err.message.contains("secret-token-value"));
        assert!(!err.message.contains("Bearer"));

        let long_msg = "x".repeat(MAX_ERROR_MESSAGE_LEN + 100);
        let bounded = AppError::new(
            AppErrorCode::InternalError,
            ErrorGuidance::RetryExplicitly,
            long_msg,
            None,
        );
        assert_eq!(bounded.message.len(), MAX_ERROR_MESSAGE_LEN);
    }

    #[test]
    fn domain_stale_approval_maps_to_stale_revision_code() {
        let err = AppError::from(DomainError::StaleApproval);
        assert_eq!(err.code, AppErrorCode::StaleRevision);
        assert_eq!(err.code.as_str(), "STALE_REVISION");
        assert_eq!(err.guidance, ErrorGuidance::RetryExplicitly);
    }

    #[test]
    fn request_and_query_enforce_bounds() {
        if let (Ok(profile), Ok(started), Ok(dur)) = (
            ProfileId::new("profile-default"),
            ZonedStartInstant::new(1_766_600_000, "UTC"),
            CheckedDurationSecs::new(600),
        ) {
            let too_long = CreateLocalWorklogRequest {
                profile_id: profile.clone(),
                project_id: None,
                task_id: None,
                started_at: started,
                duration: dur,
                description: "a".repeat(MAX_DESCRIPTION_LEN + 1),
            };
            assert!(too_long.validate().is_err());

            let bad_zero = ListWorklogsQuery {
                profile_id: profile.clone(),
                limit: 0,
                offset: 0,
            };
            assert!(bad_zero.validate().is_err());

            let bad_max = ListWorklogsQuery {
                profile_id: profile.clone(),
                limit: MAX_PAGE_LIMIT + 1,
                offset: 0,
            };
            assert!(bad_max.validate().is_err());

            let ok_query = ListWorklogsQuery {
                profile_id: profile,
                limit: 50,
                offset: 0,
            };
            assert!(ok_query.validate().is_ok());
        }
    }
}
