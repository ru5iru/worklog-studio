//! Native Jira account verification, OS credential handling, assigned-issue pagination,
//! and direct issue lookup orchestration (JWD-009, JWD-010, JWD-011).

use crate::credentials::WindowsCredentialStore;
use crate::jira_transport::{JiraTransport, JiraTransportConfig};
use crate::storage::AppStorage;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Mutex;
use worklog_core::credentials::CredentialStore;
use worklog_core::issues::{
    collect_complete_assigned_pages, SessionIssuesStore, ASSIGNED_ISSUES_JQL,
};
use worklog_core::jira_policy::{
    validate_jira_base_url, validate_jira_issue_browse_url, validate_jira_issue_key,
};
use worklog_core::provider::{AssignedIssuesPage, ExternalWorkItem};
use worklog_core::workspace::{ConnectionRecord, JIRA_API_TOKEN_DISCLOSURE};

const JIRA_CRED_SERVICE: &str = "worklog-studio.jira.connection";
const SYNTHETIC_CRED_ENV: &str = "WORKLOG_STUDIO_SYNTHETIC_CREDSTORE";

/// Holds Jira transport, session-only issues store, and optional isolated test credential store.
pub struct JiraServiceState {
    transport: JiraTransport,
    pub issues: Mutex<SessionIssuesStore>,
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
            synthetic_creds: if use_synthetic {
                Some(Mutex::new(HashMap::new()))
            } else {
                None
            },
        })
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
