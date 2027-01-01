//! Native Jira account verification, OS credential handling, assigned-issue pagination,
//! direct issue lookup, bounded session worklog caching, explicit per-entry publication,
//! and Needs-checking reconciliation (JWD-009, JWD-010, JWD-011, JWD-066, JWD-013, JWD-065, JWD-091).

use crate::credentials::WindowsCredentialStore;
use crate::jira_transport::{JiraTransport, JiraTransportConfig};
use crate::storage::{AppStorage, SplitRecovery};
use serde_json::{json, Value};
use std::cell::Cell;
use std::collections::HashMap;
use std::sync::Mutex;
use worklog_core::conflicts::{
    compute_reference_remaining_estimate, preflight_compare_worklog, PreflightConflict,
    WorklogBaseline,
};
use worklog_core::credentials::CredentialStore;
use worklog_core::issues::{
    collect_complete_assigned_pages, SessionIssuesStore, ASSIGNED_ISSUES_JQL,
};
use worklog_core::jira_policy::{
    validate_jira_base_url, validate_jira_issue_browse_url, validate_jira_issue_key,
};
use worklog_core::provider::{
    AssignedIssuesPage, ExternalWorkItem, ProviderMutationOutcome, RemoteWorklogItem,
    WorkItemTransition, WriteAuthorizationToken,
};
use worklog_core::publication::{
    evaluate_reconciliation_candidates, format_operation_marker, PendingOperationSummary,
    PublicationReceiptRecord, ReconciliationMatch,
};
use worklog_core::worklog_cache::{
    last_day_of_month, IssueEstimateMeta, MonthKey, SessionWorklogStore,
};
use worklog_core::workspace::{ConnectionRecord, JIRA_API_TOKEN_DISCLOSURE};

const JIRA_CRED_SERVICE: &str = "worklog-studio.jira.connection";
const SYNTHETIC_CRED_ENV: &str = "WORKLOG_STUDIO_SYNTHETIC_CREDSTORE";
const MAX_WORKLOG_PAGES: u32 = 50;

/// Explicit outcome returned by `publish_approved_draft` or `publish_staged_edit` (JWD-013, JWD-065, JWD-067, JWD-021).
#[derive(Debug, Clone)]
pub enum PublishDraftOutcome {
    Confirmed {
        receipt: PublicationReceiptRecord,
    },
    Rejected {
        operation_id: String,
        message: String,
    },
    NeedsChecking {
        operation_id: String,
        reason: String,
    },
    Conflict {
        operation_id: String,
        conflict: Box<PreflightConflict>,
    },
}

/// Explicit outcome returned by `execute_issue_transition` (JWD-027).
#[derive(Debug, Clone)]
pub enum TransitionOutcome {
    Confirmed {
        issue_key: String,
        transition_id: String,
        refreshed_issue: Option<Box<ExternalWorkItem>>,
    },
    Rejected {
        message: String,
    },
    NeedsChecking {
        reason: String,
    },
}

/// Transient session-only post-delete undo buffer (cleared on lock/quit/expiry; never promised across restart; JWD-022).
#[derive(Debug, Clone)]
pub struct DeletedWorklogUndoEntry {
    pub connection_id: String,
    pub item_key: String,
    pub original_remote_id: String,
    pub duration_secs: u32,
    pub started_utc: String,
    pub description: String,
    pub expires_at_epoch_secs: i64,
}

/// Explicit outcome returned by `execute_split_group` (JWD-024, JWD-025).
#[derive(Debug, Clone)]
pub enum SplitExecutionOutcome {
    Confirmed {
        operation_id: String,
        original_remote_id: String,
        new_part_remote_id: String,
        message: String,
    },
    PartialNeedsChecking {
        operation_id: String,
        known_new_part_id: Option<String>,
        original_remote_id: String,
        reason: String,
    },
    Conflict {
        operation_id: String,
        conflict: Box<PreflightConflict>,
    },
    Rejected {
        operation_id: String,
        message: String,
    },
}

/// Holds Jira transport, session-only issues & worklogs stores, transient delete undo buffer, and optional isolated test credential store.
/// What a claimed publication becomes if its function returns early.
#[derive(Clone, Copy)]
enum OnEarlyExit {
    /// Nothing was sent: release the claim so the entry can be retried.
    Release,
    /// A write may have been applied: hold it as Needs checking.
    Unknown,
    /// The outcome is already recorded.
    Settled,
}

/// Keeps a claimed operation from staying in `sending` after an error.
struct Claim<'a> {
    storage: &'a AppStorage,
    operation_id: String,
    on_exit: Cell<OnEarlyExit>,
}

impl<'a> Claim<'a> {
    fn new(storage: &'a AppStorage, operation_id: &str) -> Self {
        Self {
            storage,
            operation_id: operation_id.to_owned(),
            on_exit: Cell::new(OnEarlyExit::Release),
        }
    }

    fn set(&self, on_exit: OnEarlyExit) {
        self.on_exit.set(on_exit);
    }
}

impl Drop for Claim<'_> {
    fn drop(&mut self) {
        // Best effort: startup recovery still turns a leftover `sending` into Needs checking.
        let _ = match self.on_exit.get() {
            OnEarlyExit::Release => self.storage.record_rejected_publication(&self.operation_id),
            OnEarlyExit::Unknown => self.storage.record_unknown_publication(&self.operation_id),
            OnEarlyExit::Settled => Ok(()),
        };
    }
}

pub struct JiraServiceState {
    transport: JiraTransport,
    pub issues: Mutex<SessionIssuesStore>,
    pub worklogs: Mutex<SessionWorklogStore>,
    pub deleted_undo_buffer: Mutex<Option<DeletedWorklogUndoEntry>>,
    /// Used ONLY when `WORKLOG_STUDIO_SYNTHETIC_CREDSTORE=1` for isolated automated tests
    /// so tests never leave leftover credentials in the user's Windows Credential Manager.
    synthetic_creds: Option<Mutex<HashMap<String, String>>>,
}

impl JiraServiceState {
    pub fn new() -> Result<Self, String> {
        let transport = JiraTransport::new(JiraTransportConfig::default())?;
        let use_synthetic = std::env::var(SYNTHETIC_CRED_ENV).is_ok_and(|v| v.trim() == "1");
        Ok(Self {
            transport,
            issues: Mutex::new(SessionIssuesStore::default()),
            worklogs: Mutex::new(SessionWorklogStore::default()),
            deleted_undo_buffer: Mutex::new(None),
            synthetic_creds: if use_synthetic {
                Some(Mutex::new(HashMap::new()))
            } else {
                None
            },
        })
    }

    /// Purges all transient remote issues, worklogs, and post-delete undo buffer from RAM (app lock / exit; JWD-066, JWD-022).
    pub fn purge_session_caches(&self) {
        if let Ok(mut guard) = self.issues.lock() {
            *guard = SessionIssuesStore::default();
        }
        if let Ok(mut guard) = self.worklogs.lock() {
            guard.purge_all();
        }
        if let Ok(mut guard) = self.deleted_undo_buffer.lock() {
            *guard = None;
        }
    }

    fn save_secret(&self, cred_ref: &str, email: &str, api_token: &str) -> Result<(), String> {
        let encoded = format!("{email}\n{api_token}");
        if let Some(mem) = &self.synthetic_creds {
            let mut guard = mem
                .lock()
                .map_err(|_| "Synthetic credential store lock poisoned.".to_owned())?;
            guard.insert(cred_ref.to_owned(), encoded);
            return Ok(());
        }
        WindowsCredentialStore
            .set_secret(JIRA_CRED_SERVICE, cred_ref, &encoded)
            .map_err(|e| e.to_string())
    }

    fn load_secret(&self, cred_ref: &str) -> Result<(String, String), String> {
        let raw = if let Some(mem) = &self.synthetic_creds {
            let guard = mem
                .lock()
                .map_err(|_| "Synthetic credential store lock poisoned.".to_owned())?;
            guard
                .get(cred_ref)
                .cloned()
                .ok_or_else(|| "Stored Jira credentials not found; reconnect account.".to_owned())?
        } else {
            WindowsCredentialStore
                .get_secret(JIRA_CRED_SERVICE, cred_ref)
                .map_err(|e| e.to_string())?
        };
        let Some((email, token)) = raw.split_once('\n') else {
            return Err("Stored Jira credentials are malformed; reconnect account.".to_owned());
        };
        Ok((email.to_owned(), token.to_owned()))
    }

    /// Verifies `/rest/api/3/myself` BEFORE persisting credentials or SQLite row (JWD-009).
    #[allow(clippy::too_many_arguments)]
    pub fn verify_and_save_connection(
        &self,
        storage: &AppStorage,
        profile_id: &str,
        site_url: &str,
        email: &str,
        api_token: &str,
        safe_name: Option<&str>,
    ) -> Result<(ConnectionRecord, bool, String, &'static str), String> {
        let valid_email = email.trim();
        let valid_token = api_token.trim();
        if valid_email.is_empty() || valid_token.is_empty() {
            return Err("Jira email and API token are required.".to_owned());
        }
        let valid_site =
            validate_jira_base_url(site_url, crate::jira_transport::synthetic_http_allowed())
                .map_err(|e| e.to_string())?;

        // 1. Verify /myself BEFORE touching Windows Credential Manager or SQLite.
        let (_status, myself, _retries) = self
            .transport
            .get_json(&valid_site, "/rest/api/3/myself", valid_email, valid_token)
            .map_err(|e| e.to_string())?;

        let account_id = myself
            .get("accountId")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| "Jira /myself response missing verified accountId.".to_owned())?
            .to_owned();
        let display_name = myself
            .get("displayName")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("Jira User")
            .to_owned();

        let label = safe_name
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| format!("{display_name} ({valid_site})"));

        // Stable deterministic credential reference per (profile, site, accountId)
        let cred_ref = format!(
            "jira-{}-{}",
            profile_id.chars().take(16).collect::<String>(),
            account_id
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                .take(32)
                .collect::<String>()
        );

        // 2. Persist token in OS Credential Manager, then upsert SQLite metadata row.
        self.save_secret(&cred_ref, valid_email, valid_token)?;
        let (record, updated_existing) = storage.upsert_verified_connection(
            profile_id,
            "jira_cloud",
            &valid_site,
            &account_id,
            &label,
            &cred_ref,
        )?;

        Ok((
            record,
            updated_existing,
            display_name,
            JIRA_API_TOKEN_DISCLOSURE,
        ))
    }

    /// Re-verifies an existing saved connection using its OS-held credentials (JWD-009).
    pub fn test_connection(
        &self,
        storage: &AppStorage,
        profile_id: &str,
        connection_id: &str,
    ) -> Result<(String, String, String), String> {
        let conn = storage
            .get_connection(profile_id, connection_id)?
            .ok_or_else(|| "Connection not found for this profile.".to_owned())?;
        let (email, token) = self.load_secret(&conn.credential_ref)?;
        let (_status, myself, _retries) = self
            .transport
            .get_json(&conn.resource_id, "/rest/api/3/myself", &email, &token)
            .map_err(|e| e.to_string())?;
        let account_id = myself
            .get("accountId")
            .and_then(Value::as_str)
            .unwrap_or(&conn.verified_user_id)
            .to_owned();
        let display_name = myself
            .get("displayName")
            .and_then(Value::as_str)
            .unwrap_or(&conn.safe_name)
            .to_owned();
        Ok((account_id, display_name, conn.resource_id))
    }

    /// Loads the complete cursor-paginated assigned issue list into session memory (JWD-010).
    pub fn load_assigned_issues(
        &self,
        storage: &AppStorage,
        profile_id: &str,
        connection_id: &str,
    ) -> Result<Vec<ExternalWorkItem>, String> {
        let conn = storage
            .get_connection(profile_id, connection_id)?
            .ok_or_else(|| "Connection not found for this profile.".to_owned())?;
        let (email, token) = self.load_secret(&conn.credential_ref)?;
        let base_url = conn.resource_id.clone();

        let all_items = collect_complete_assigned_pages(|page_token| {
            let path = match page_token {
                Some(tok) => format!(
                    "/rest/api/3/search/jql?jql={}&nextPageToken={}",
                    percent_encode_query(ASSIGNED_ISSUES_JQL),
                    percent_encode_query(tok)
                ),
                None => format!(
                    "/rest/api/3/search/jql?jql={}",
                    percent_encode_query(ASSIGNED_ISSUES_JQL)
                ),
            };
            let (_status, json, _retries) =
                self.transport.get_json(&base_url, &path, &email, &token)?;
            let issues = json
                .get("issues")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| parse_jira_issue(connection_id, &base_url, v))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            let next_page_token = json
                .get("nextPageToken")
                .and_then(Value::as_str)
                .map(str::to_owned);
            let is_last = json
                .get("isLast")
                .and_then(Value::as_bool)
                .unwrap_or(next_page_token.is_none());
            Ok(AssignedIssuesPage {
                items: issues,
                next_page_token,
                is_last,
            })
        })
        .map_err(|e| e.to_string())?;

        if let Ok(mut guard) = self.issues.lock() {
            guard.replace_assigned(connection_id, all_items.clone());
        }
        Ok(all_items)
    }

    /// Direct issue lookup by validated key without redefining assigned membership (JWD-011).
    pub fn find_issue_by_key(
        &self,
        storage: &AppStorage,
        profile_id: &str,
        connection_id: &str,
        raw_key: &str,
    ) -> Result<ExternalWorkItem, String> {
        // Strict key validation runs in Rust BEFORE any outgoing HTTP request!
        let valid_key = validate_jira_issue_key(raw_key).map_err(|e| e.to_string())?;
        let conn = storage
            .get_connection(profile_id, connection_id)?
            .ok_or_else(|| "Connection not found for this profile.".to_owned())?;
        let (email, token) = self.load_secret(&conn.credential_ref)?;
        let path = format!("/rest/api/3/issue/{valid_key}");
        let (_status, json, _retries) = self
            .transport
            .get_json(&conn.resource_id, &path, &email, &token)
            .map_err(|e| e.to_string())?;
        let item = parse_jira_issue(connection_id, &conn.resource_id, &json)
            .ok_or_else(|| format!("Jira returned an unreadable issue payload for {valid_key}."))?;
        if let Ok(mut guard) = self.issues.lock() {
            guard.record_inspected_issue(item.clone());
        }
        Ok(item)
    }

    /// Validates an external HTTPS Jira issue URL before system browser navigation (JWD-011).
    pub fn validated_external_issue_url(
        &self,
        storage: &AppStorage,
        profile_id: &str,
        connection_id: &str,
        raw_key: &str,
    ) -> Result<String, String> {
        let conn = storage
            .get_connection(profile_id, connection_id)?
            .ok_or_else(|| "Connection not found for this profile.".to_owned())?;
        validate_jira_issue_browse_url(&conn.resource_id, raw_key).map_err(|e| e.to_string())
    }

    /// Fetches paginated remote worklogs for one issue into bounded session RAM only (JWD-066).
    /// Never persists remote worklog payloads to SQLite and rejects stale-generation responses.
    pub fn fetch_issue_worklogs(
        &self,
        storage: &AppStorage,
        profile_id: &str,
        connection_id: &str,
        raw_issue_key: &str,
    ) -> Result<(Vec<RemoteWorklogItem>, bool, String), String> {
        let valid_key = validate_jira_issue_key(raw_issue_key).map_err(|e| e.to_string())?;
        let conn = storage
            .get_connection(profile_id, connection_id)?
            .ok_or_else(|| "Connection not found for this profile.".to_owned())?;
        let (email, token) = self.load_secret(&conn.credential_ref)?;

        let mut all_items = Vec::new();
        let mut start_at: u32 = 0;
        let mut complete = false;

        for _ in 0..MAX_WORKLOG_PAGES {
            let path =
                format!("/rest/api/3/issue/{valid_key}/worklog?startAt={start_at}&maxResults=100");
            let (_status, json, _retries) = self
                .transport
                .get_json(&conn.resource_id, &path, &email, &token)
                .map_err(|e| e.to_string())?;

            let page_items = json
                .get("worklogs")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| parse_jira_worklog(&valid_key, v))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            let page_len = u32::try_from(page_items.len()).unwrap_or(0);
            all_items.extend(page_items);

            let total = json
                .get("total")
                .and_then(Value::as_u64)
                .and_then(|t| u32::try_from(t).ok())
                .unwrap_or_else(|| u32::try_from(all_items.len()).unwrap_or(0));

            start_at = start_at.saturating_add(page_len);
            if page_len == 0 || start_at >= total {
                complete = true;
                break;
            }
        }

        // Re-check current connection generation before storing in session RAM
        let fresh_conn = storage
            .get_connection(profile_id, connection_id)?
            .ok_or_else(|| "Connection was disconnected while fetching worklogs.".to_owned())?;
        if fresh_conn.generation != conn.generation {
            return Err(
                "Connection generation changed during fetch; stale worklogs discarded.".to_owned(),
            );
        }

        let mut guard = self
            .worklogs
            .lock()
            .map_err(|_| "Session worklogs store lock poisoned.".to_owned())?;
        let stored = guard.store_issue_worklogs(
            connection_id,
            fresh_conn.generation,
            &valid_key,
            all_items,
            complete,
        );
        if !stored {
            return Err(
                "Stale connection generation rejected by session worklog cache.".to_owned(),
            );
        }
        let (cached_items, cached_complete) =
            guard.issue_worklogs_all_authors(connection_id, &valid_key);
        Ok((cached_items, cached_complete, fresh_conn.verified_user_id))
    }

    /// Executes one explicitly approved draft publication intent with zero automatic retry (JWD-013, JWD-065).
    #[allow(clippy::too_many_arguments)]
    pub fn publish_approved_draft(
        &self,
        storage: &AppStorage,
        profile_id: &str,
        local_id: &str,
        expected_revision: i64,
        connection_id: &str,
        raw_issue_key: &str,
        approval_hash: &str,
    ) -> Result<PublishDraftOutcome, String> {
        let valid_key = validate_jira_issue_key(raw_issue_key).map_err(|e| e.to_string())?;
        let conn = storage
            .get_connection(profile_id, connection_id)?
            .ok_or_else(|| "Target connection not found for this profile.".to_owned())?;
        let (email, token) = self.load_secret(&conn.credential_ref)?;

        let (op_id, attempt_id, draft) = storage.claim_publication_operation(
            profile_id,
            local_id,
            expected_revision,
            connection_id,
            &valid_key,
            approval_hash,
        )?;
        let claim = Claim::new(storage, &op_id);

        let auth = WriteAuthorizationToken {
            local_id: draft.local_id.clone(),
            expected_revision: draft.revision,
            approval_hash: approval_hash.trim().to_owned(),
            attempt_id,
        };

        let marker = format_operation_marker(&op_id);
        let comment_text = if draft.description.trim().is_empty() {
            marker
        } else {
            format!("{}\n{}", draft.description.trim(), marker)
        };
        let started_jira = format_jira_started_utc(&draft.start_utc);
        let body = json!({
            "timeSpentSeconds": draft.duration_secs,
            "started": started_jira,
            "comment": {
                "type": "doc",
                "version": 1,
                "content": [
                    {
                        "type": "paragraph",
                        "content": [
                            {
                                "type": "text",
                                "text": comment_text
                            }
                        ]
                    }
                ]
            }
        });

        let api_path = format!("/rest/api/3/issue/{valid_key}/worklog");
        claim.set(OnEarlyExit::Unknown);
        let outcome = self
            .transport
            .send_authorized_mutation(
                connection_id,
                &valid_key,
                reqwest::Method::POST,
                &conn.resource_id,
                &api_path,
                &email,
                &token,
                Some(&body),
                &auth,
            )
            .map_err(|e| {
                claim.set(OnEarlyExit::Release);
                e.to_string()
            })?;

        match outcome {
            ProviderMutationOutcome::Confirmed { remote_worklog_id } => {
                if remote_worklog_id.trim().is_empty() {
                    storage.record_unknown_publication(&op_id)?;
                    claim.set(OnEarlyExit::Settled);
                    return Ok(PublishDraftOutcome::NeedsChecking {
                        operation_id: op_id,
                        reason: "Provider returned 2xx without a remote worklog ID; reconcile before retrying."
                            .to_owned(),
                    });
                }
                let receipt =
                    storage.commit_confirmed_publication(profile_id, &op_id, &remote_worklog_id)?;
                claim.set(OnEarlyExit::Settled);
                Ok(PublishDraftOutcome::Confirmed { receipt })
            }
            ProviderMutationOutcome::Rejected { error } => {
                storage.record_rejected_publication(&op_id)?;
                claim.set(OnEarlyExit::Settled);
                Ok(PublishDraftOutcome::Rejected {
                    operation_id: op_id,
                    message: error.to_string(),
                })
            }
            ProviderMutationOutcome::NeedsChecking { reason } => {
                storage.record_unknown_publication(&op_id)?;
                claim.set(OnEarlyExit::Settled);
                Ok(PublishDraftOutcome::NeedsChecking {
                    operation_id: op_id,
                    reason,
                })
            }
        }
    }

    /// Inspects bounded remote worklogs in session RAM to look for strong evidence of a
    /// `Needs checking` operation without performing any write or automatic replay (JWD-091).
    pub fn check_reconciliation_candidates(
        &self,
        storage: &AppStorage,
        profile_id: &str,
        operation_id: &str,
    ) -> Result<
        (
            PendingOperationSummary,
            ReconciliationMatch,
            Vec<RemoteWorklogItem>,
        ),
        String,
    > {
        let ops = storage.list_pending_operations(profile_id)?;
        let op = ops
            .into_iter()
            .find(|o| o.operation_id == operation_id && o.state == "unknown")
            .ok_or_else(|| {
                "No matching Needs checking operation found for this profile.".to_owned()
            })?;

        let (items, _complete, _verified_uid) = self.fetch_issue_worklogs(
            storage,
            profile_id,
            &op.connection_id,
            &op.target_issue_key,
        )?;
        let match_result = match storage.split_recovery(profile_id, operation_id)? {
            Some(split) => split_evidence(&split, &items),
            None => evaluate_reconciliation_candidates(&op.operation_id, None, &items),
        };
        Ok((op, match_result, items))
    }

    /// Confirms an existing remote worklog identity for a `Needs checking` operation,
    /// writing the minimal receipt and removing the completed draft with ZERO provider write (JWD-091).
    pub fn reconcile_link_confirmed(
        &self,
        storage: &AppStorage,
        profile_id: &str,
        operation_id: &str,
        remote_worklog_id: &str,
    ) -> Result<PublicationReceiptRecord, String> {
        let remote_id = remote_worklog_id.trim();
        if remote_id.is_empty() {
            return Err("A Jira worklog ID is required to link.".to_owned());
        }
        let op = storage
            .list_pending_operations(profile_id)?
            .into_iter()
            .find(|o| o.operation_id == operation_id && o.state == "unknown")
            .ok_or_else(|| {
                "No matching Needs checking operation found for this profile.".to_owned()
            })?;
        let Some(split) = storage.split_recovery(profile_id, operation_id)? else {
            return storage.commit_confirmed_publication(profile_id, operation_id, remote_id);
        };

        // A split link is checked against Jira, so the wrong part can never be closed.
        let (items, _complete, _uid) = self.fetch_issue_worklogs(
            storage,
            profile_id,
            &op.connection_id,
            &op.target_issue_key,
        )?;
        let found = items
            .iter()
            .find(|w| w.remote_worklog_id == remote_id)
            .ok_or_else(|| "That worklog was not found on this issue.".to_owned())?;
        match &split.new_part {
            Some(part) => {
                let expected = split.known_new_id.as_deref();
                if remote_id == split.original_remote_id
                    || expected.is_some_and(|id| id != remote_id)
                    || found.duration_secs != part.duration_secs
                {
                    return Err("That worklog is not the second part of this split.".to_owned());
                }
                storage.resolve_split_new_part(profile_id, &split, remote_id)
            }
            None => {
                if remote_id != split.original_remote_id {
                    return Err("Only the original worklog can complete this split.".to_owned());
                }
                if found.duration_secs != split.original_part_secs {
                    return Err(
                        "Jira still shows the original at a different length. Mark it not applied, then publish the update."
                            .to_owned(),
                    );
                }
                storage.commit_confirmed_publication_with_outcome(
                    profile_id,
                    &split.original_operation_id,
                    remote_id,
                    "split",
                )
            }
        }
    }

    /// Lists only the current Jira-offered transitions for `(connection_id, issue_key)` (JWD-027).
    pub fn list_issue_transitions(
        &self,
        storage: &AppStorage,
        profile_id: &str,
        connection_id: &str,
        raw_issue_key: &str,
    ) -> Result<Vec<WorkItemTransition>, String> {
        let valid_key = validate_jira_issue_key(raw_issue_key).map_err(|e| e.to_string())?;
        let conn = storage
            .get_connection(profile_id, connection_id)?
            .ok_or_else(|| "Connection not found for this profile.".to_owned())?;
        let (email, token) = self.load_secret(&conn.credential_ref)?;
        let path = format!("/rest/api/3/issue/{valid_key}/transitions");
        let (_status, json, _retries) = self
            .transport
            .get_json(&conn.resource_id, &path, &email, &token)
            .map_err(|e| e.to_string())?;
        let transitions = json
            .get("transitions")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| {
                        let id = v.get("id").and_then(Value::as_str)?.trim().to_owned();
                        let name = v.get("name").and_then(Value::as_str)?.trim().to_owned();
                        if id.is_empty() || name.is_empty() {
                            return None;
                        }
                        Some(WorkItemTransition {
                            transition_id: id,
                            name,
                        })
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        Ok(transitions)
    }

    /// Executes an explicit, separately confirmed Jira status transition outside the worklog Publish queue (JWD-027).
    pub fn execute_issue_transition(
        &self,
        storage: &AppStorage,
        profile_id: &str,
        connection_id: &str,
        raw_issue_key: &str,
        transition_id: &str,
    ) -> Result<TransitionOutcome, String> {
        let valid_key = validate_jira_issue_key(raw_issue_key).map_err(|e| e.to_string())?;
        let clean_tid = transition_id.trim();
        if clean_tid.is_empty() || clean_tid.len() > 64 {
            return Err("Transition ID must be 1..=64 characters.".to_owned());
        }
        let conn = storage
            .get_connection(profile_id, connection_id)?
            .ok_or_else(|| "Connection not found for this profile.".to_owned())?;
        let (email, token) = self.load_secret(&conn.credential_ref)?;

        let auth = WriteAuthorizationToken {
            local_id: format!("transition-{valid_key}"),
            expected_revision: 1,
            approval_hash: format!("explicit-transition-{clean_tid}"),
            attempt_id: format!("att-tr-{valid_key}-{clean_tid}"),
        };
        let body = json!({ "transition": { "id": clean_tid } });
        let path = format!("/rest/api/3/issue/{valid_key}/transitions");
        let outcome = self
            .transport
            .send_authorized_mutation(
                connection_id,
                &valid_key,
                reqwest::Method::POST,
                &conn.resource_id,
                &path,
                &email,
                &token,
                Some(&body),
                &auth,
            )
            .map_err(|e| e.to_string())?;

        match outcome {
            ProviderMutationOutcome::Confirmed { .. } => {
                let refreshed = self
                    .find_issue_by_key(storage, profile_id, connection_id, &valid_key)
                    .ok()
                    .map(Box::new);
                Ok(TransitionOutcome::Confirmed {
                    issue_key: valid_key,
                    transition_id: clean_tid.to_owned(),
                    refreshed_issue: refreshed,
                })
            }
            ProviderMutationOutcome::Rejected { error } => Ok(TransitionOutcome::Rejected {
                message: error.to_string(),
            }),
            ProviderMutationOutcome::NeedsChecking { reason } => {
                Ok(TransitionOutcome::NeedsChecking { reason })
            }
        }
    }

    /// Preflights a staged remote worklog edit against the latest remote baseline and publishes
    /// via PUT using the reference remaining-estimate formula (JWD-067, JWD-021).
    #[allow(clippy::too_many_arguments)]
    pub fn publish_staged_edit(
        &self,
        storage: &AppStorage,
        profile_id: &str,
        local_id: &str,
        expected_revision: i64,
        connection_id: &str,
        raw_issue_key: &str,
        approval_hash: &str,
    ) -> Result<PublishDraftOutcome, String> {
        let valid_key = validate_jira_issue_key(raw_issue_key).map_err(|e| e.to_string())?;
        let conn = storage
            .get_connection(profile_id, connection_id)?
            .ok_or_else(|| "Target connection not found for this profile.".to_owned())?;
        let (email, token) = self.load_secret(&conn.credential_ref)?;

        let (change_id, change_kind, base_json_opt) = storage
            .get_pending_change_meta(profile_id, local_id)?
            .ok_or_else(|| "Draft has no staged pending change.".to_owned())?;
        // An update left over from a split must not move the remaining estimate (JWD-154).
        let split_remainder = change_kind == "update"
            && storage
                .list_pending_change_kinds(profile_id)?
                .get(local_id)
                .is_some_and(|(_, group)| group.is_some());

        if change_kind != "update" && change_kind != "delete" {
            return self.publish_approved_draft(
                storage,
                profile_id,
                local_id,
                expected_revision,
                connection_id,
                &valid_key,
                approval_hash,
            );
        }
        let base_json = base_json_opt
            .ok_or_else(|| "Staged update is missing its captured remote baseline.".to_owned())?;
        let base_val: Value = serde_json::from_str(&base_json)
            .map_err(|_| "Corrupted baseline JSON in pending_changes.".to_owned())?;
        let base = WorklogBaseline {
            remote_worklog_id: base_val
                .get("remoteWorklogId")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned(),
            item_key: base_val
                .get("itemKey")
                .and_then(Value::as_str)
                .unwrap_or(&valid_key)
                .to_owned(),
            started_utc: base_val
                .get("startedUtc")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned(),
            duration_secs: base_val
                .get("durationSecs")
                .and_then(Value::as_u64)
                .and_then(|n| u32::try_from(n).ok())
                .unwrap_or(0),
            description: base_val
                .get("description")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned(),
        };

        let (op_id, attempt_id, draft) = storage.claim_publication_operation(
            profile_id,
            local_id,
            expected_revision,
            connection_id,
            &valid_key,
            approval_hash,
        )?;
        let claim = Claim::new(storage, &op_id);

        // 1. Fresh preflight fetch of remote worklogs & fresh issue remaining estimate
        let (remote_items, _complete, _uid) =
            self.fetch_issue_worklogs(storage, profile_id, connection_id, &valid_key)?;
        let latest_remote = remote_items
            .iter()
            .find(|w| w.remote_worklog_id == base.remote_worklog_id);
        let desired = WorklogBaseline {
            remote_worklog_id: base.remote_worklog_id.clone(),
            item_key: valid_key.clone(),
            started_utc: format_jira_started_utc(&draft.start_utc),
            duration_secs: draft.duration_secs,
            description: draft.description.clone(),
        };

        if let Err(conflict) = preflight_compare_worklog(&base, &desired, latest_remote) {
            let remote_json = conflict.latest_remote.as_ref().map(|r| {
                json!({
                    "remoteWorklogId": r.remote_worklog_id,
                    "itemKey": r.item_key,
                    "startedUtc": r.started_utc,
                    "durationSecs": r.duration_secs,
                    "description": r.description,
                })
                .to_string()
            });
            storage.record_preflight_conflict(
                &change_id,
                conflict.kind.as_str(),
                remote_json.as_deref(),
            )?;
            storage.record_rejected_publication(&op_id)?;
            claim.set(OnEarlyExit::Settled);
            return Ok(PublishDraftOutcome::Conflict {
                operation_id: op_id,
                conflict,
            });
        }

        let auth = WriteAuthorizationToken {
            local_id: draft.local_id.clone(),
            expected_revision: draft.revision,
            approval_hash: approval_hash.trim().to_owned(),
            attempt_id,
        };

        if change_kind == "delete" {
            let api_path = format!(
                "/rest/api/3/issue/{valid_key}/worklog/{}",
                base.remote_worklog_id
            );
            claim.set(OnEarlyExit::Unknown);
            let outcome = self
                .transport
                .send_authorized_mutation(
                    connection_id,
                    &valid_key,
                    reqwest::Method::DELETE,
                    &conn.resource_id,
                    &api_path,
                    &email,
                    &token,
                    None,
                    &auth,
                )
                .map_err(|e| {
                    claim.set(OnEarlyExit::Release);
                    e.to_string()
                })?;
            return match outcome {
                ProviderMutationOutcome::Confirmed { .. } => {
                    let now_secs = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_secs() as i64)
                        .unwrap_or(0);
                    if let Ok(mut buf) = self.deleted_undo_buffer.lock() {
                        *buf = Some(DeletedWorklogUndoEntry {
                            connection_id: connection_id.to_owned(),
                            item_key: valid_key.clone(),
                            original_remote_id: base.remote_worklog_id.clone(),
                            duration_secs: base.duration_secs,
                            started_utc: base.started_utc.clone(),
                            description: base.description.clone(),
                            expires_at_epoch_secs: now_secs.saturating_add(300),
                        });
                    }
                    let receipt = storage.commit_confirmed_publication_with_outcome(
                        profile_id,
                        &op_id,
                        &base.remote_worklog_id,
                        "delete",
                    )?;
                    claim.set(OnEarlyExit::Settled);
                    Ok(PublishDraftOutcome::Confirmed { receipt })
                }
                ProviderMutationOutcome::Rejected { error } => {
                    storage.record_rejected_publication(&op_id)?;
                    claim.set(OnEarlyExit::Settled);
                    Ok(PublishDraftOutcome::Rejected {
                        operation_id: op_id,
                        message: error.to_string(),
                    })
                }
                ProviderMutationOutcome::NeedsChecking { reason } => {
                    storage.record_unknown_publication(&op_id)?;
                    claim.set(OnEarlyExit::Settled);
                    Ok(PublishDraftOutcome::NeedsChecking {
                        operation_id: op_id,
                        reason,
                    })
                }
            };
        }

        // 2. Fetch fresh issue remaining estimate for reference formula (JWD-021)
        let fresh_remaining = self
            .find_issue_by_key(storage, profile_id, connection_id, &valid_key)
            .ok()
            .and_then(|i| i.remaining_estimate_secs);
        let new_remaining = compute_reference_remaining_estimate(
            fresh_remaining,
            base.duration_secs,
            draft.duration_secs,
        );

        let api_path = match new_remaining {
            _ if split_remainder => format!(
                "/rest/api/3/issue/{valid_key}/worklog/{}?adjustEstimate=leave",
                base.remote_worklog_id
            ),
            Some(secs) => format!(
                "/rest/api/3/issue/{valid_key}/worklog/{}?adjustEstimate=new&newEstimate={secs}s",
                base.remote_worklog_id
            ),
            None => format!(
                "/rest/api/3/issue/{valid_key}/worklog/{}?adjustEstimate=auto",
                base.remote_worklog_id
            ),
        };
        let body = json!({
            "timeSpentSeconds": draft.duration_secs,
            "started": format_jira_started_utc(&draft.start_utc),
            "comment": {
                "type": "doc",
                "version": 1,
                "content": [
                    {
                        "type": "paragraph",
                        "content": [
                            {
                                "type": "text",
                                "text": draft.description.trim()
                            }
                        ]
                    }
                ]
            }
        });

        claim.set(OnEarlyExit::Unknown);
        let outcome = self
            .transport
            .send_authorized_mutation(
                connection_id,
                &valid_key,
                reqwest::Method::PUT,
                &conn.resource_id,
                &api_path,
                &email,
                &token,
                Some(&body),
                &auth,
            )
            .map_err(|e| {
                claim.set(OnEarlyExit::Release);
                e.to_string()
            })?;
        match outcome {
            ProviderMutationOutcome::Confirmed { remote_worklog_id } => {
                let rid = if remote_worklog_id.trim().is_empty() {
                    base.remote_worklog_id
                } else {
                    remote_worklog_id
                };
                let receipt = storage.commit_confirmed_publication_with_outcome(
                    profile_id, &op_id, &rid, "update",
                )?;
                claim.set(OnEarlyExit::Settled);
                Ok(PublishDraftOutcome::Confirmed { receipt })
            }
            ProviderMutationOutcome::Rejected { error } => {
                storage.record_rejected_publication(&op_id)?;
                claim.set(OnEarlyExit::Settled);
                Ok(PublishDraftOutcome::Rejected {
                    operation_id: op_id,
                    message: error.to_string(),
                })
            }
            ProviderMutationOutcome::NeedsChecking { reason } => {
                storage.record_unknown_publication(&op_id)?;
                claim.set(OnEarlyExit::Settled);
                Ok(PublishDraftOutcome::NeedsChecking {
                    operation_id: op_id,
                    reason,
                })
            }
        }
    }

    /// Executes an explicitly two-part confirmed split group by preflighting the original,
    /// creating the second part (`adjustEstimate=leave`), and updating the original (`adjustEstimate=leave`).
    /// Partial or unknown steps persist known IDs in `publication_operation_steps` without replay or compensation (JWD-024, JWD-025).
    #[allow(clippy::too_many_arguments)]
    pub fn execute_split_group(
        &self,
        storage: &AppStorage,
        profile_id: &str,
        connection_id: &str,
        raw_issue_key: &str,
        part1_local_id: &str,
        part1_expected_rev: i64,
        part1_approval_hash: &str,
        part2_local_id: &str,
        part2_expected_rev: i64,
        part2_approval_hash: &str,
    ) -> Result<SplitExecutionOutcome, String> {
        let valid_key = validate_jira_issue_key(raw_issue_key).map_err(|e| e.to_string())?;
        let conn = storage
            .get_connection(profile_id, connection_id)?
            .ok_or_else(|| "Target connection not found for this profile.".to_owned())?;
        let (email, token) = self.load_secret(&conn.credential_ref)?;

        let (c1_id, _k1, b1_opt) = storage
            .get_pending_change_meta(profile_id, part1_local_id)?
            .ok_or_else(|| "Split part 1 has no staged pending change.".to_owned())?;
        let (c2_id, _k2, b2_opt) = storage
            .get_pending_change_meta(profile_id, part2_local_id)?
            .ok_or_else(|| "Split part 2 has no staged pending change.".to_owned())?;

        // Identify whichever part carries the captured remote baseline as original (part 1)
        let (
            change_id,
            base_json,
            orig_local_id,
            orig_rev,
            orig_hash,
            new_local_id,
            new_rev,
            new_hash,
        ) = if let Some(b1) = b1_opt {
            (
                c1_id,
                b1,
                part1_local_id,
                part1_expected_rev,
                part1_approval_hash,
                part2_local_id,
                part2_expected_rev,
                part2_approval_hash,
            )
        } else if let Some(b2) = b2_opt {
            (
                c2_id,
                b2,
                part2_local_id,
                part2_expected_rev,
                part2_approval_hash,
                part1_local_id,
                part1_expected_rev,
                part1_approval_hash,
            )
        } else {
            return Err("Split group is missing its captured remote baseline.".to_owned());
        };
        let base_val: Value = serde_json::from_str(&base_json)
            .map_err(|_| "Corrupted split baseline JSON.".to_owned())?;
        let base = WorklogBaseline {
            remote_worklog_id: base_val
                .get("remoteWorklogId")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned(),
            item_key: valid_key.clone(),
            started_utc: base_val
                .get("startedUtc")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned(),
            duration_secs: base_val
                .get("durationSecs")
                .and_then(Value::as_u64)
                .and_then(|n| u32::try_from(n).ok())
                .unwrap_or(0),
            description: base_val
                .get("description")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned(),
        };

        // Atomically claim BOTH parts before issuing Step 1!
        let (op_id, att1, part1) = storage.claim_publication_operation(
            profile_id,
            orig_local_id,
            orig_rev,
            connection_id,
            &valid_key,
            orig_hash,
        )?;
        let (op2_id, att2, part2) = match storage.claim_publication_operation(
            profile_id,
            new_local_id,
            new_rev,
            connection_id,
            &valid_key,
            new_hash,
        ) {
            Ok(v) => v,
            Err(e) => {
                storage.record_rejected_publication(&op_id)?;
                return Err(e);
            }
        };

        let claim1 = Claim::new(storage, &op_id);
        let claim2 = Claim::new(storage, &op2_id);
        let settle = |on_exit| {
            claim1.set(on_exit);
            claim2.set(on_exit);
        };

        // 1. Preflight original remote worklog before Step 1
        let (remote_items, _complete, _uid) =
            self.fetch_issue_worklogs(storage, profile_id, connection_id, &valid_key)?;
        let latest_remote = remote_items
            .iter()
            .find(|w| w.remote_worklog_id == base.remote_worklog_id);
        let desired = WorklogBaseline {
            remote_worklog_id: base.remote_worklog_id.clone(),
            item_key: valid_key.clone(),
            started_utc: format_jira_started_utc(&part1.start_utc),
            duration_secs: part1.duration_secs,
            description: part1.description.clone(),
        };
        if let Err(conflict) = preflight_compare_worklog(&base, &desired, latest_remote) {
            storage.record_preflight_conflict(&change_id, conflict.kind.as_str(), None)?;
            storage.record_rejected_publication(&op_id)?;
            storage.record_rejected_publication(&op2_id)?;
            settle(OnEarlyExit::Settled);
            return Ok(SplitExecutionOutcome::Conflict {
                operation_id: op_id,
                conflict,
            });
        }

        // 2. Step 1: POST second part with adjustEstimate=leave
        let post_path = format!("/rest/api/3/issue/{valid_key}/worklog?adjustEstimate=leave");
        let auth2 = WriteAuthorizationToken {
            local_id: part2.local_id.clone(),
            expected_revision: part2.revision,
            approval_hash: new_hash.trim().to_owned(),
            attempt_id: att2,
        };
        let post_body = json!({
            "timeSpentSeconds": part2.duration_secs,
            "started": format_jira_started_utc(&part2.start_utc),
            "comment": {
                "type": "doc",
                "version": 1,
                "content": [{ "type": "paragraph", "content": [{ "type": "text", "text": format!("{}\n{}", part2.description.trim(), format_operation_marker(&op_id)) }] }]
            }
        });
        // Recorded before sending, so a crash leaves evidence of which step ran.
        storage.record_operation_step(&op_id, 1, "create_second_part", None, "sending")?;
        settle(OnEarlyExit::Unknown);
        let step1 = self
            .transport
            .send_authorized_mutation(
                connection_id,
                &valid_key,
                reqwest::Method::POST,
                &conn.resource_id,
                &post_path,
                &email,
                &token,
                Some(&post_body),
                &auth2,
            )
            .map_err(|e| {
                settle(OnEarlyExit::Release);
                e.to_string()
            })?;

        let new_part_remote_id = match step1 {
            ProviderMutationOutcome::Confirmed { remote_worklog_id }
                if !remote_worklog_id.trim().is_empty() =>
            {
                storage
                    .record_operation_step(
                        &op_id,
                        1,
                        "create_second_part",
                        Some(&remote_worklog_id),
                        "confirmed",
                    )
                    .map_err(|e| {
                        format!(
                            "Jira created the second part as worklog {remote_worklog_id}, but it could not be recorded: {e}"
                        )
                    })?;
                remote_worklog_id
            }
            ProviderMutationOutcome::Rejected { error } => {
                storage.record_operation_step(&op_id, 1, "create_second_part", None, "rejected")?;
                storage.record_rejected_publication(&op_id)?;
                storage.record_rejected_publication(&op2_id)?;
                settle(OnEarlyExit::Settled);
                return Ok(SplitExecutionOutcome::Rejected {
                    operation_id: op_id,
                    message: error.to_string(),
                });
            }
            _ => {
                storage.record_unknown_publication(&op_id)?;
                storage.record_unknown_publication(&op2_id)?;
                storage.record_operation_step(&op_id, 1, "create_second_part", None, "unknown")?;
                settle(OnEarlyExit::Settled);
                return Ok(SplitExecutionOutcome::PartialNeedsChecking {
                    operation_id: op_id,
                    known_new_part_id: None,
                    original_remote_id: base.remote_worklog_id,
                    reason:
                        "Split Step 1 outcome unknown; reconcile before retrying or compensating."
                            .to_owned(),
                });
            }
        };

        // 3. Step 2: PUT original worklog retaining its remote ID with adjustEstimate=leave
        let put_path = format!(
            "/rest/api/3/issue/{valid_key}/worklog/{}?adjustEstimate=leave",
            base.remote_worklog_id
        );
        let auth1 = WriteAuthorizationToken {
            local_id: part1.local_id.clone(),
            expected_revision: part1.revision,
            approval_hash: orig_hash.trim().to_owned(),
            attempt_id: att1,
        };
        let put_body = json!({
            "timeSpentSeconds": part1.duration_secs,
            "started": format_jira_started_utc(&part1.start_utc),
            "comment": {
                "type": "doc",
                "version": 1,
                "content": [{ "type": "paragraph", "content": [{ "type": "text", "text": part1.description.trim() }] }]
            }
        });
        storage.record_operation_step(
            &op_id,
            2,
            "update_original",
            Some(&base.remote_worklog_id),
            "sending",
        )?;
        let step2 = self
            .transport
            .send_authorized_mutation(
                connection_id,
                &valid_key,
                reqwest::Method::PUT,
                &conn.resource_id,
                &put_path,
                &email,
                &token,
                Some(&put_body),
                &auth1,
            )
            // Part 2 already exists in Jira, so even an unsent step 2 needs reconciliation.
            .unwrap_or_else(|e| ProviderMutationOutcome::NeedsChecking {
                reason: e.to_string(),
            });

        match step2 {
            ProviderMutationOutcome::Confirmed { .. } => {
                storage.record_operation_step(
                    &op_id,
                    2,
                    "update_original",
                    Some(&base.remote_worklog_id),
                    "confirmed",
                )?;
                storage.commit_confirmed_publication_with_outcome(
                    profile_id,
                    &op_id,
                    &base.remote_worklog_id,
                    "split",
                )?;
                storage.record_additional_receipt_and_delete_draft(
                    profile_id,
                    &op2_id,
                    new_local_id,
                    connection_id,
                    &new_part_remote_id,
                    "split",
                )?;
                settle(OnEarlyExit::Settled);
                Ok(SplitExecutionOutcome::Confirmed {
                    operation_id: op_id,
                    original_remote_id: base.remote_worklog_id,
                    new_part_remote_id,
                    message: "Split completed (adjustEstimate=leave): original updated and second part created."
                        .to_owned(),
                })
            }
            _ => {
                // Step 1 succeeded, Step 2 failed/unknown: persist known Step 1 ID, hold in Needs checking, NEVER auto-compensate!
                storage.record_unknown_publication(&op_id)?;
                storage.record_operation_step(
                    &op_id,
                    2,
                    "update_original",
                    Some(&base.remote_worklog_id),
                    "unknown",
                )?;
                storage.record_additional_receipt_and_delete_draft(
                    profile_id,
                    &op2_id,
                    new_local_id,
                    connection_id,
                    &new_part_remote_id,
                    "split",
                )?;
                settle(OnEarlyExit::Settled);
                Ok(SplitExecutionOutcome::PartialNeedsChecking {
                    operation_id: op_id,
                    known_new_part_id: Some(new_part_remote_id),
                    original_remote_id: base.remote_worklog_id,
                    reason: "Partial split: Step 1 created the second part, but Step 2 (update original) did not confirm. Reconcile manually without auto-replay or auto-compensation."
                        .to_owned(),
                })
            }
        }
    }

    /// Loads complete requested calendar months into bounded session memory on demand (JWD-030).
    ///
    /// - Fetches strictly one month at a time using complete cursor pagination and verified-user filtering.
    /// - Never persists remote worklogs to SQLite or touches active local drafts.
    /// - Returns explicit coverage status, last-success time, and unavailable scope on failure.
    pub fn load_summary_history_months(
        &self,
        storage: &AppStorage,
        profile_id: &str,
        connection_filter: Option<&str>,
        months: &[MonthKey],
        force_refresh: bool,
    ) -> Result<SummaryHistoryLoadOutcome, String> {
        let all_conns = storage.list_connections(profile_id)?;
        let target_conns: Vec<ConnectionRecord> = match connection_filter {
            Some(cid) if !cid.trim().is_empty() => all_conns
                .into_iter()
                .filter(|c| c.connection_id == cid)
                .collect(),
            _ => all_conns,
        };

        if target_conns.is_empty() {
            return Ok(SummaryHistoryLoadOutcome {
                has_connections: false,
                complete: false,
                last_success_utc: None,
                unavailable_scope: None,
                remote_items: Vec::new(),
                issue_estimates: HashMap::new(),
                loaded_month_count: 0,
                requested_month_count: months.len(),
            });
        }

        let mut all_complete = !months.is_empty();
        let mut last_success_utc: Option<String> = None;
        let mut unavailable_parts: Vec<String> = Vec::new();
        let mut remote_items: Vec<(String, String, RemoteWorklogItem)> = Vec::new();
        let mut issue_estimates: HashMap<(String, String), IssueEstimateMeta> = HashMap::new();
        let mut loaded_month_count: usize = 0;

        for conn in &target_conns {
            for &month in months {
                let already_loaded = !force_refresh
                    && self
                        .worklogs
                        .lock()
                        .map(|g| g.has_complete_month(&conn.connection_id, conn.generation, month))
                        .unwrap_or(false);
                if already_loaded {
                    continue;
                }

                match self.fetch_one_month_for_connection(conn, month) {
                    Ok(fetched) => {
                        // Re-check generation before storing to prevent late repopulation
                        let fresh = storage.get_connection(profile_id, &conn.connection_id)?;
                        if fresh.map(|c| c.generation) == Some(conn.generation) {
                            if let Ok(mut guard) = self.worklogs.lock() {
                                let _ = guard.store_month_worklogs(
                                    &conn.connection_id,
                                    conn.generation,
                                    month,
                                    fetched.items,
                                    fetched.issue_meta,
                                    fetched.complete,
                                    Some(fetched.now_utc),
                                    if fetched.complete {
                                        None
                                    } else {
                                        Some(
                                            "Month pagination cap reached before completion."
                                                .into(),
                                        )
                                    },
                                );
                            }
                        }
                    }
                    Err(err_msg) => {
                        let fresh = storage.get_connection(profile_id, &conn.connection_id)?;
                        if fresh.map(|c| c.generation) == Some(conn.generation) {
                            if let Ok(mut guard) = self.worklogs.lock() {
                                let _ = guard.store_month_worklogs(
                                    &conn.connection_id,
                                    conn.generation,
                                    month,
                                    Vec::new(),
                                    HashMap::new(),
                                    false,
                                    None,
                                    Some(err_msg),
                                );
                            }
                        }
                    }
                }
            }

            // Collect coverage snapshot from session RAM for this connection
            let snap = self
                .worklogs
                .lock()
                .map_err(|_| "Session worklogs lock poisoned.".to_owned())?
                .month_coverage(
                    &conn.connection_id,
                    conn.generation,
                    &conn.verified_user_id,
                    months,
                );
            loaded_month_count = loaded_month_count.max(snap.loaded_months.len());
            if let Some(ts) = snap.last_success_utc {
                if last_success_utc
                    .as_ref()
                    .map(|prev| &ts > prev)
                    .unwrap_or(true)
                {
                    last_success_utc = Some(ts);
                }
            }
            if !snap.complete {
                all_complete = false;
                let missing_str: Vec<String> = snap
                    .missing_or_failed_months
                    .iter()
                    .map(|(y, m)| format!("{y:04}-{m:02}"))
                    .collect();
                let err_suffix = snap
                    .error_message
                    .map(|e| format!(" ({e})"))
                    .unwrap_or_default();
                unavailable_parts.push(format!(
                    "{}: {}{}",
                    conn.safe_name,
                    missing_str.join(", "),
                    err_suffix
                ));
            }
            for item in snap.verified_user_items {
                remote_items.push((conn.connection_id.clone(), conn.safe_name.clone(), item));
            }
            for (ikey, meta) in snap.issue_meta {
                issue_estimates.insert((conn.connection_id.clone(), ikey), meta);
            }
        }

        Ok(SummaryHistoryLoadOutcome {
            has_connections: true,
            complete: all_complete,
            last_success_utc,
            unavailable_scope: if unavailable_parts.is_empty() {
                None
            } else {
                Some(unavailable_parts.join("; "))
            },
            remote_items,
            issue_estimates,
            loaded_month_count,
            requested_month_count: months.len(),
        })
    }

    fn fetch_one_month_for_connection(
        &self,
        conn: &ConnectionRecord,
        month: MonthKey,
    ) -> Result<FetchedMonthSlice, String> {
        let (email, token) = self.load_secret(&conn.credential_ref)?;
        let last_day = last_day_of_month(month.0, month.1);
        let jql = format!(
            "worklogAuthor = currentUser() AND worklogDate >= \"{:04}-{:02}-01\" AND worklogDate <= \"{:04}-{:02}-{:02}\"",
            month.0, month.1, month.0, month.1, last_day
        );

        let mut issue_keys: Vec<String> = Vec::new();
        let mut issue_meta: HashMap<String, IssueEstimateMeta> = HashMap::new();
        let mut next_token: Option<String> = None;
        let mut search_complete = false;

        for _ in 0..MAX_WORKLOG_PAGES {
            let path = match &next_token {
                Some(tok) => format!(
                    "/rest/api/3/search/jql?jql={}&fields=summary,project,timeoriginalestimate,timespent,timeestimate&nextPageToken={}",
                    percent_encode_query(&jql),
                    percent_encode_query(tok)
                ),
                None => format!(
                    "/rest/api/3/search/jql?jql={}&fields=summary,project,timeoriginalestimate,timespent,timeestimate",
                    percent_encode_query(&jql)
                ),
            };
            let (_status, json, _retries) = self
                .transport
                .get_json(&conn.resource_id, &path, &email, &token)
                .map_err(|e| e.to_string())?;

            if let Some(arr) = json.get("issues").and_then(Value::as_array) {
                for issue in arr {
                    if let Some(key) = issue.get("key").and_then(Value::as_str) {
                        let fields = issue.get("fields").unwrap_or(&Value::Null);
                        let summary = fields
                            .get("summary")
                            .and_then(Value::as_str)
                            .unwrap_or(key)
                            .to_owned();
                        let project_key = fields
                            .get("project")
                            .and_then(|p| p.get("key"))
                            .and_then(Value::as_str)
                            .map(str::to_owned)
                            .unwrap_or_else(|| {
                                key.split('-').next().unwrap_or("UNASSIGNED").to_owned()
                            });
                        let orig = fields.get("timeoriginalestimate").and_then(Value::as_u64);
                        let spent = fields.get("timespent").and_then(Value::as_u64);
                        let rem = fields.get("timeestimate").and_then(Value::as_u64);
                        if !issue_meta.contains_key(key) {
                            issue_keys.push(key.to_owned());
                            issue_meta.insert(
                                key.to_owned(),
                                IssueEstimateMeta {
                                    item_key: key.to_owned(),
                                    summary,
                                    project_key,
                                    original_estimate_secs: orig,
                                    time_spent_secs: spent,
                                    remaining_estimate_secs: rem,
                                },
                            );
                        }
                    }
                }
            }
            next_token = json
                .get("nextPageToken")
                .and_then(Value::as_str)
                .map(str::to_owned);
            let is_last = json
                .get("isLast")
                .and_then(Value::as_bool)
                .unwrap_or(next_token.is_none());
            if is_last || next_token.is_none() {
                search_complete = true;
                break;
            }
        }

        let mut all_worklogs: Vec<RemoteWorklogItem> = Vec::new();
        let mut all_pages_ok = search_complete;

        for key in &issue_keys {
            let mut start_at: u32 = 0;
            let mut issue_complete = false;
            for _ in 0..MAX_WORKLOG_PAGES {
                let path =
                    format!("/rest/api/3/issue/{key}/worklog?startAt={start_at}&maxResults=100");
                let (_status, json, _retries) = self
                    .transport
                    .get_json(&conn.resource_id, &path, &email, &token)
                    .map_err(|e| e.to_string())?;
                let page_items = json
                    .get("worklogs")
                    .and_then(Value::as_array)
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|v| parse_jira_worklog(key, v))
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default();
                let page_len = u32::try_from(page_items.len()).unwrap_or(0);
                all_worklogs.extend(page_items);
                let total = json
                    .get("total")
                    .and_then(Value::as_u64)
                    .and_then(|t| u32::try_from(t).ok())
                    .unwrap_or_else(|| u32::try_from(all_worklogs.len()).unwrap_or(0));
                start_at = start_at.saturating_add(page_len);
                if page_len == 0 || start_at >= total {
                    issue_complete = true;
                    break;
                }
            }
            if !issue_complete {
                all_pages_ok = false;
            }
        }

        let now_utc = worklog_core::summary::current_utc_iso();
        Ok(FetchedMonthSlice {
            items: all_worklogs,
            issue_meta,
            complete: all_pages_ok,
            now_utc,
        })
    }
}

struct FetchedMonthSlice {
    items: Vec<RemoteWorklogItem>,
    issue_meta: HashMap<String, IssueEstimateMeta>,
    complete: bool,
    now_utc: String,
}

/// On-demand Summary history load result returned to the Tauri adapter (JWD-030).
#[derive(Debug, Clone)]
pub struct SummaryHistoryLoadOutcome {
    pub has_connections: bool,
    pub complete: bool,
    pub last_success_utc: Option<String>,
    pub unavailable_scope: Option<String>,
    pub remote_items: Vec<(String, String, RemoteWorklogItem)>,
    pub issue_estimates: HashMap<(String, String), IssueEstimateMeta>,
    pub loaded_month_count: usize,
    pub requested_month_count: usize,
}

fn format_jira_started_utc(start_utc: &str) -> String {
    let trimmed = start_utc.trim();
    if let Some(base) = trimmed.strip_suffix('Z') {
        if base.contains('.') {
            format!("{base}+0000")
        } else {
            format!("{base}.000+0000")
        }
    } else {
        trimmed.to_owned()
    }
}

fn extract_adf_plain_text(node: &Value) -> String {
    if let Some(s) = node.as_str() {
        return s.to_owned();
    }
    let mut parts = Vec::new();
    if let Some(text) = node.get("text").and_then(Value::as_str) {
        parts.push(text.to_owned());
    }
    if let Some(children) = node.get("content").and_then(Value::as_array) {
        for child in children {
            let sub = extract_adf_plain_text(child);
            if !sub.is_empty() {
                parts.push(sub);
            }
        }
    }
    parts.join(" ")
}

fn parse_jira_worklog(issue_key: &str, v: &Value) -> Option<RemoteWorklogItem> {
    let id = v.get("id").and_then(Value::as_str)?.trim().to_owned();
    if id.is_empty() {
        return None;
    }
    let author_id = v
        .get("author")
        .and_then(|a| a.get("accountId"))
        .and_then(Value::as_str)
        .unwrap_or("unknown")
        .to_owned();
    let started_utc = v
        .get("started")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let duration_secs = v
        .get("timeSpentSeconds")
        .and_then(Value::as_u64)
        .and_then(|n| u32::try_from(n).ok())
        .unwrap_or(0);
    let description = v
        .get("comment")
        .map(extract_adf_plain_text)
        .unwrap_or_default();

    Some(RemoteWorklogItem {
        remote_worklog_id: id,
        item_key: issue_key.to_owned(),
        author_id,
        started_utc,
        duration_secs,
        description,
    })
}

fn percent_encode_query(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() * 2);
    for b in raw.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn parse_jira_issue(connection_id: &str, base_url: &str, v: &Value) -> Option<ExternalWorkItem> {
    let key = v.get("key").and_then(Value::as_str)?.trim().to_owned();
    if key.is_empty() {
        return None;
    }
    let fields = v.get("fields").unwrap_or(&Value::Null);
    let summary = fields
        .get("summary")
        .and_then(Value::as_str)
        .unwrap_or("(no summary)")
        .to_owned();
    let status_name = fields
        .get("status")
        .and_then(|s| s.get("name"))
        .and_then(Value::as_str)
        .unwrap_or("Unknown")
        .to_owned();
    let priority_name = fields
        .get("priority")
        .and_then(|p| p.get("name"))
        .and_then(Value::as_str)
        .map(str::to_owned);
    let due_date = fields
        .get("duedate")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let updated_at = fields
        .get("updated")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let assignee_name = fields
        .get("assignee")
        .and_then(|a| a.get("displayName"))
        .and_then(Value::as_str)
        .map(str::to_owned);
    let original_estimate_secs = fields.get("timeoriginalestimate").and_then(Value::as_u64);
    let remaining_estimate_secs = fields.get("timeestimate").and_then(Value::as_u64);
    let time_spent_secs = fields.get("timespent").and_then(Value::as_u64);
    let browse_url = validate_jira_issue_browse_url(base_url, &key).ok();

    Some(ExternalWorkItem {
        connection_id: connection_id.to_owned(),
        item_key: key,
        summary,
        status_name,
        priority_name,
        due_date,
        updated_at,
        assignee_name,
        original_estimate_secs,
        remaining_estimate_secs,
        time_spent_secs,
        browse_url,
    })
}

// Test-only: the loopback Jira stand-in lives under tests/, never in a product build.
/// What Jira shows about an unresolved split: the second part's marker carries the
/// original operation ID, and a completed step 2 leaves the original at its part length.
fn split_evidence(split: &SplitRecovery, items: &[RemoteWorklogItem]) -> ReconciliationMatch {
    let found = match &split.new_part {
        Some(part) => {
            let others: Vec<RemoteWorklogItem> = items
                .iter()
                .filter(|w| {
                    w.remote_worklog_id != split.original_remote_id
                        && w.duration_secs == part.duration_secs
                })
                .cloned()
                .collect();
            return evaluate_reconciliation_candidates(
                &split.original_operation_id,
                split.known_new_id.as_deref(),
                &others,
            );
        }
        None => items.iter().find(|w| {
            w.remote_worklog_id == split.original_remote_id
                && w.duration_secs == split.original_part_secs
        }),
    };
    match found {
        Some(original) => ReconciliationMatch::StrongEvidence {
            remote_worklog_id: original.remote_worklog_id.clone(),
            evidence_reason: "The original worklog already shows its shortened length.",
        },
        None => ReconciliationMatch::InsufficientEvidence {
            candidate_count: items.len(),
        },
    }
}

#[cfg(test)]
#[path = "../tests/support/publication.rs"]
pub(crate) mod publication_tests;
