//! Pure Jira endpoint/key/URL validation, retry policy, redaction, and concurrency bounds (JWD-008, JWD-011).
//!
//! Zero HTTP crates or Tauri dependencies; reused by `jira_transport`, `issues`, and abuse tests.

use crate::contracts::{AppError, AppErrorCode, AppResult, ErrorGuidance};
use std::collections::HashMap;
use std::sync::{Arc, Condvar, Mutex};

/// Maximum response body size accepted from Jira REST endpoints (4 MiB).
pub const MAX_JIRA_RESPONSE_BYTES: usize = 4 * 1024 * 1024;

/// Global concurrency bound for reads and bulk writes (FR-041).
pub const MAX_CONCURRENT_REQUESTS: usize = 4;

/// Maximum automatic retry attempts for idempotent GET reads on 429/5xx.
pub const MAX_READ_RETRIES: u32 = 3;

/// Cap on Retry-After backoff honored during read retries (seconds).
pub const MAX_RETRY_AFTER_SECS: u64 = 15;

/// Validates a Jira site base URL.
/// Production requires `https://<host>` with no credentials, query, fragment, or path traversal.
/// Loopback `http://127.0.0.1:<port>` is permitted ONLY when `allow_loopback_synthetic == true`.
pub fn validate_jira_base_url(raw: &str, allow_loopback_synthetic: bool) -> AppResult<String> {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.is_empty() || trimmed.len() > 256 {
        return Err(AppError::new(
            AppErrorCode::InvalidInput,
            ErrorGuidance::FixInput,
            "Jira site URL must be between 1 and 256 characters.",
            None,
        ));
    }
    if trimmed.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err(AppError::new(
            AppErrorCode::InvalidInput,
            ErrorGuidance::FixInput,
            "Jira site URL cannot contain whitespace or control characters.",
            None,
        ));
    }
    if trimmed.contains('@') || trimmed.contains('?') || trimmed.contains('#') {
        return Err(AppError::new(
            AppErrorCode::InvalidInput,
            ErrorGuidance::FixInput,
            "Jira site URL must not contain embedded credentials, query parameters, or fragments.",
            None,
        ));
    }

    let (is_https, rest) = if let Some(r) = trimmed.strip_prefix("https://") {
        (true, r)
    } else if allow_loopback_synthetic {
        if let Some(r) = trimmed.strip_prefix("http://") {
            (false, r)
        } else {
            return Err(AppError::new(
                AppErrorCode::InvalidInput,
                ErrorGuidance::FixInput,
                "Jira site URL must use https:// (or loopback http://127.0.0.1:<port> in synthetic mode).",
                None,
            ));
        }
    } else {
        return Err(AppError::new(
            AppErrorCode::InvalidInput,
            ErrorGuidance::FixInput,
            "Jira site URL must use https://.",
            None,
        ));
    };

    if rest.is_empty() || rest.contains('/') || rest.contains('\\') {
        return Err(AppError::new(
            AppErrorCode::InvalidInput,
            ErrorGuidance::FixInput,
            "Jira site URL must be an origin only (e.g. https://your-site.atlassian.net).",
            None,
        ));
    }

    if !is_https && !rest.starts_with("127.0.0.1:") {
        return Err(AppError::new(
            AppErrorCode::InvalidInput,
            ErrorGuidance::FixInput,
            "Synthetic HTTP is restricted strictly to http://127.0.0.1:<port>.",
            None,
        ));
    }

    Ok(trimmed.to_owned())
}

/// Validates a Jira REST API relative path (must stay strictly under `/rest/api/3/`).
pub fn validate_jira_api_path(path: &str) -> AppResult<()> {
    if !path.starts_with("/rest/api/3/") {
        return Err(AppError::new(
            AppErrorCode::InvalidInput,
            ErrorGuidance::FixInput,
            "Jira transport permits only /rest/api/3/ endpoints.",
            None,
        ));
    }
    if path.contains("..")
        || path.contains("://")
        || path.contains('@')
        || path.chars().any(|c| c.is_control())
    {
        return Err(AppError::new(
            AppErrorCode::InvalidInput,
            ErrorGuidance::FixInput,
            "Jira API path contains disallowed characters or traversal.",
            None,
        ));
    }
    Ok(())
}

/// Validates a strict Jira issue key (`^[A-Z][A-Z0-9_]{0,19}-[1-9][0-9]{0,9}$`).
/// Invalid keys fail in Rust without issuing any outgoing HTTP request (JWD-011).
pub fn validate_jira_issue_key(raw: &str) -> AppResult<String> {
    let key = raw.trim().to_ascii_uppercase();
    let Some((project, number)) = key.split_once('-') else {
        return Err(AppError::new(
            AppErrorCode::InvalidInput,
            ErrorGuidance::FixInput,
            "Jira issue key must have PROJECT-123 format.",
            None,
        ));
    };
    if project.is_empty()
        || project.len() > 20
        || !project
            .bytes()
            .next()
            .is_some_and(|b| b.is_ascii_uppercase())
        || !project
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
    {
        return Err(AppError::new(
            AppErrorCode::InvalidInput,
            ErrorGuidance::FixInput,
            "Jira project key prefix must start with A-Z and contain only A-Z, 0-9, or '_'.",
            None,
        ));
    }
    if number.is_empty()
        || number.len() > 10
        || number.starts_with('0')
        || !number.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(AppError::new(
            AppErrorCode::InvalidInput,
            ErrorGuidance::FixInput,
            "Jira issue number must be a positive integer.",
            None,
        ));
    }
    Ok(key)
}

/// Builds a strictly validated HTTPS Jira issue browse URL for system browser navigation (JWD-011).
/// Never allows `http://`, `javascript:`, `file:`, userinfo, or unvalidated paths.
pub fn validate_jira_issue_browse_url(base_url: &str, issue_key: &str) -> AppResult<String> {
    let https_base = validate_jira_base_url(base_url, false)?;
    let valid_key = validate_jira_issue_key(issue_key)?;
    Ok(format!("{https_base}/browse/{valid_key}"))
}

/// Decides whether an idempotent read HTTP status code is eligible for bounded retry.
pub const fn is_retryable_read_status(status: u16) -> bool {
    status == 429 || (status >= 500 && status <= 599)
}

/// Parses and caps a `Retry-After` integer header value (seconds).
pub fn parse_retry_after_secs(header_value: Option<&str>, attempt: u32) -> u64 {
    if let Some(raw) = header_value {
        if let Ok(secs) = raw.trim().parse::<u64>() {
            return secs.clamp(1, MAX_RETRY_AFTER_SECS);
        }
    }
    (1u64 << attempt.min(3)).min(MAX_RETRY_AFTER_SECS)
}

/// Global concurrency gate bounding active reads/bulk writes to `max_permits` (default 4).
#[derive(Debug)]
pub struct BoundedConcurrencyGate {
    max_permits: usize,
    active: Mutex<usize>,
    cvar: Condvar,
}

impl BoundedConcurrencyGate {
    pub fn new(max_permits: usize) -> Self {
        Self {
            max_permits: max_permits.max(1),
            active: Mutex::new(0),
            cvar: Condvar::new(),
        }
    }

    pub fn acquire(&self) -> Result<ConcurrencyPermit<'_>, String> {
        let mut guard = self
            .active
            .lock()
            .map_err(|_| "Concurrency gate lock poisoned.".to_owned())?;
        while *guard >= self.max_permits {
            guard = self
                .cvar
                .wait(guard)
                .map_err(|_| "Concurrency gate condvar poisoned.".to_owned())?;
        }
        *guard += 1;
        Ok(ConcurrencyPermit { gate: self })
    }
}

pub struct ConcurrencyPermit<'a> {
    gate: &'a BoundedConcurrencyGate,
}

impl Drop for ConcurrencyPermit<'_> {
    fn drop(&mut self) {
        if let Ok(mut guard) = self.gate.active.lock() {
            *guard = guard.saturating_sub(1);
            self.gate.cvar.notify_one();
        }
    }
}

type IssueLockMap = HashMap<(String, String), Arc<Mutex<()>>>;

/// Serializes conflicting estimate/worklog mutations for the same `(connection_id, issue_key)`.
#[derive(Debug, Default)]
pub struct IssueWriteSerializer {
    locks: Mutex<IssueLockMap>,
}

impl IssueWriteSerializer {
    pub fn lock_for(&self, connection_id: &str, issue_key: &str) -> Result<Arc<Mutex<()>>, String> {
        let mut map = self
            .locks
            .lock()
            .map_err(|_| "Issue serializer map lock poisoned.".to_owned())?;
        let key = (connection_id.to_owned(), issue_key.to_owned());
        Ok(Arc::clone(
            map.entry(key).or_insert_with(|| Arc::new(Mutex::new(()))),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::{
        is_retryable_read_status, parse_retry_after_secs, validate_jira_api_path,
        validate_jira_base_url, validate_jira_issue_browse_url, validate_jira_issue_key,
        BoundedConcurrencyGate, MAX_RETRY_AFTER_SECS,
    };

    #[test]
    fn base_url_and_api_path_reject_http_userinfo_and_traversal() {
        assert_eq!(
            validate_jira_base_url("https://acme.atlassian.net/", false),
            Ok("https://acme.atlassian.net".to_owned())
        );
        assert!(validate_jira_base_url("http://acme.atlassian.net", false).is_err());
        assert!(validate_jira_base_url("https://user:pass@acme.atlassian.net", false).is_err());
        assert!(validate_jira_base_url("https://acme.atlassian.net/extra", false).is_err());
        assert!(validate_jira_base_url("http://127.0.0.1:8080", true).is_ok());
        assert!(validate_jira_base_url("http://192.168.1.5:8080", true).is_err());

        assert!(validate_jira_api_path("/rest/api/3/myself").is_ok());
        assert!(validate_jira_api_path("/rest/api/3/../admin").is_err());
        assert!(validate_jira_api_path("/other/endpoint").is_err());
    }

    #[test]
    fn issue_key_and_browse_url_reject_malformed_or_non_https() {
        assert_eq!(validate_jira_issue_key("wls-12"), Ok("WLS-12".to_owned()));
        assert!(validate_jira_issue_key("WLS-0").is_err());
        assert!(validate_jira_issue_key("bad key").is_err());
        assert!(validate_jira_issue_key("../WLS-1").is_err());

        assert_eq!(
            validate_jira_issue_browse_url("https://acme.atlassian.net", "wls-12"),
            Ok("https://acme.atlassian.net/browse/WLS-12".to_owned())
        );
        assert!(validate_jira_issue_browse_url("http://127.0.0.1:8080", "WLS-12").is_err());
        assert!(validate_jira_issue_browse_url("javascript:alert(1)", "WLS-12").is_err());
    }

    #[test]
    fn retry_policy_and_concurrency_gate_enforce_bounds() {
        assert!(is_retryable_read_status(429));
        assert!(is_retryable_read_status(503));
        assert!(!is_retryable_read_status(400));
        assert!(!is_retryable_read_status(401));
        assert_eq!(parse_retry_after_secs(Some("999"), 0), MAX_RETRY_AFTER_SECS);

        let gate = BoundedConcurrencyGate::new(2);
        let p1 = gate.acquire();
        let p2 = gate.acquire();
        assert!(p1.is_ok() && p2.is_ok());
        drop(p1);
        drop(p2);
    }
}
