//! Capability-aware provider-neutral adapter interface and registry (JWD-059).
//!
//! Pure portable Rust core: zero HTTP crates, zero Jira JSON shapes, zero Tauri dependencies.
//! Unsupported capabilities return typed `AppErrorCode::UnsupportedCapability` results.

use crate::contracts::{AppError, AppErrorCode, AppResult, ErrorGuidance};
use std::collections::BTreeMap;

/// Explicit capability flags advertised by a worklog provider adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProviderCapabilities {
    pub supports_jql_search: bool,
    pub supports_direct_lookup: bool,
    pub supports_worklog_reads: bool,
    pub supports_worklog_writes: bool,
    pub supports_estimates: bool,
    pub supports_transitions: bool,
}

/// Verified account identity returned by provider authentication check (no secrets).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedAccountIdentity {
    pub provider_kind: String,
    pub resource_id: String,
    pub verified_user_id: String,
    pub display_name: String,
    pub safe_email_hint: Option<String>,
}

/// Provider-neutral external work item metadata (kept in session memory, never a worklog-history ledger).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExternalWorkItem {
    pub connection_id: String,
    pub item_key: String,
    pub summary: String,
    pub status_name: String,
    pub priority_name: Option<String>,
    pub due_date: Option<String>,
    pub updated_at: Option<String>,
    pub assignee_name: Option<String>,
    pub original_estimate_secs: Option<u64>,
    pub remaining_estimate_secs: Option<u64>,
    pub time_spent_secs: Option<u64>,
    pub browse_url: Option<String>,
}

/// One cursor-paginated page of assigned work items.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssignedIssuesPage {
    pub items: Vec<ExternalWorkItem>,
    pub next_page_token: Option<String>,
    pub is_last: bool,
}

/// Provider-neutral remote worklog record held in session RAM only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteWorklogItem {
    pub remote_worklog_id: String,
    pub item_key: String,
    pub author_id: String,
    pub started_utc: String,
    pub duration_secs: u32,
    pub description: String,
}

/// Explicit per-entry write authorization bound to exact draft identity and revision (FR-026, FR-040).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteAuthorizationToken {
    pub local_id: String,
    pub expected_revision: i64,
    pub approval_hash: String,
    pub attempt_id: String,
}

impl WriteAuthorizationToken {
    pub fn validate(&self) -> AppResult<()> {
        if self.local_id.trim().is_empty()
            || self.expected_revision < 1
            || self.approval_hash.trim().is_empty()
            || self.attempt_id.trim().is_empty()
        {
            return Err(AppError::new(
                AppErrorCode::InvalidInput,
                ErrorGuidance::RetryExplicitly,
                "Write authorization token requires non-empty local_id, approval_hash, attempt_id, and revision >= 1.",
                None,
            ));
        }
        Ok(())
    }
}

/// Explicit outcome of a provider mutation attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProviderMutationOutcome {
    Confirmed { remote_worklog_id: String },
    Rejected { error: AppError },
    NeedsChecking { reason: String },
}

/// Optional status transition metadata when `supports_transitions == true`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkItemTransition {
    pub transition_id: String,
    pub name: String,
}

/// Capability-aware provider adapter port implemented by Jira and any future provider.
pub trait WorklogProvider {
    fn provider_kind(&self) -> &'static str;
    fn capabilities(&self) -> ProviderCapabilities;

    fn verify_identity(&self) -> AppResult<VerifiedAccountIdentity>;

    fn fetch_assigned_issues_page(
        &self,
        connection_id: &str,
        jql_or_filter: &str,
        page_token: Option<&str>,
    ) -> AppResult<AssignedIssuesPage>;

    fn fetch_issue_by_key(
        &self,
        connection_id: &str,
        item_key: &str,
    ) -> AppResult<ExternalWorkItem>;

    fn fetch_worklogs_page(
        &self,
        item_key: &str,
        start_at: u32,
    ) -> AppResult<(Vec<RemoteWorklogItem>, bool)>;

    fn create_worklog(
        &self,
        item_key: &str,
        started_utc: &str,
        duration_secs: u32,
        description: &str,
        auth: &WriteAuthorizationToken,
    ) -> AppResult<ProviderMutationOutcome>;

    fn update_worklog(
        &self,
        item_key: &str,
        remote_worklog_id: &str,
        started_utc: &str,
        duration_secs: u32,
        description: &str,
        auth: &WriteAuthorizationToken,
    ) -> AppResult<ProviderMutationOutcome>;

    fn delete_worklog(
        &self,
        item_key: &str,
        remote_worklog_id: &str,
        auth: &WriteAuthorizationToken,
    ) -> AppResult<ProviderMutationOutcome>;

    fn list_transitions(&self, _item_key: &str) -> AppResult<Vec<WorkItemTransition>> {
        Err(AppError::new(
            AppErrorCode::UnsupportedCapability,
            ErrorGuidance::NoActionRequired,
            format!(
                "Provider '{}' does not support status transitions.",
                self.provider_kind()
            ),
            None,
        ))
    }
}

/// Descriptor stored in the bundled `ProviderRegistry`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderDescriptor {
    pub kind: &'static str,
    pub display_name: &'static str,
    pub capabilities: ProviderCapabilities,
}

/// Bundled registry of supported worklog providers.
#[derive(Debug, Default)]
pub struct ProviderRegistry {
    providers: BTreeMap<&'static str, ProviderDescriptor>,
}

impl ProviderRegistry {
    pub fn with_defaults() -> Self {
        let mut reg = Self::default();
        reg.register(ProviderDescriptor {
            kind: "jira_cloud",
            display_name: "Jira Cloud (API token)",
            capabilities: ProviderCapabilities {
                supports_jql_search: true,
                supports_direct_lookup: true,
                supports_worklog_reads: true,
                supports_worklog_writes: true,
                supports_estimates: true,
                supports_transitions: true,
            },
        });
        reg
    }

    pub fn register(&mut self, descriptor: ProviderDescriptor) {
        self.providers.insert(descriptor.kind, descriptor);
    }

    pub fn get(&self, kind: &str) -> Option<&ProviderDescriptor> {
        self.providers.get(kind)
    }

    pub fn list(&self) -> Vec<&ProviderDescriptor> {
        self.providers.values().collect()
    }
}
