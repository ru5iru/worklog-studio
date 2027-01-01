//! Bounded Rust Jira HTTP transport (JWD-008).
//!
//! Enforces strict HTTPS/loopback-synthetic URL validation, `/rest/api/3/` path scope,
//! `Policy::none()` redirect denial, bounded response size (4 MiB), global concurrency cap (4),
//! per-(connection, issue) write serialization, read-only bounded 429/5xx retries, and
//! zero automatic write replay (`NeedsChecking` on ambiguous timeout/disconnect).

use base64::Engine;
use reqwest::blocking::Client;
use reqwest::redirect::Policy;
use serde_json::Value;
use std::io::Read;
use std::thread;
use std::time::Duration;
use worklog_core::contracts::{AppError, AppErrorCode, AppResult, ErrorGuidance};
use worklog_core::jira_policy::{
    is_retryable_read_status, parse_retry_after_secs, validate_jira_api_path,
    validate_jira_base_url, BoundedConcurrencyGate, IssueWriteSerializer, MAX_CONCURRENT_REQUESTS,
    MAX_JIRA_RESPONSE_BYTES, MAX_READ_RETRIES,
};
use worklog_core::provider::{ProviderMutationOutcome, WriteAuthorizationToken};

const SYNTHETIC_HTTP_ENV: &str = "WORKLOG_STUDIO_ALLOW_SYNTHETIC_HTTP";

/// Returns whether loopback `http://127.0.0.1:<port>` is explicitly enabled for synthetic tests.
pub fn synthetic_http_allowed() -> bool {
    std::env::var(SYNTHETIC_HTTP_ENV).is_ok_and(|v| v.trim() == "1")
}

/// Configuration for a `JiraTransport` instance.
#[derive(Debug, Clone)]
pub struct JiraTransportConfig {
    pub timeout: Duration,
    pub max_response_bytes: usize,
    pub max_read_retries: u32,
    pub retry_backoff_scale_ms: u64,
    pub allow_loopback_synthetic: bool,
}

impl Default for JiraTransportConfig {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(15),
            max_response_bytes: MAX_JIRA_RESPONSE_BYTES,
            max_read_retries: MAX_READ_RETRIES,
            retry_backoff_scale_ms: 1_000,
            allow_loopback_synthetic: synthetic_http_allowed(),
        }
    }
}

/// Bounded, secret-redacting Jira REST v3 HTTP transport.
pub struct JiraTransport {
    client: Client,
    config: JiraTransportConfig,
    concurrency: BoundedConcurrencyGate,
    write_serializer: IssueWriteSerializer,
}

impl JiraTransport {
    pub fn new(config: JiraTransportConfig) -> Result<Self, String> {
        let client = Client::builder()
            .redirect(Policy::none())
            .timeout(config.timeout)
            .user_agent("WorklogStudio/0.0.0")
            .build()
            .map_err(|err| format!("Failed to build Jira HTTP client: {err}"))?;
        Ok(Self {
            client,
            config,
            concurrency: BoundedConcurrencyGate::new(MAX_CONCURRENT_REQUESTS),
            write_serializer: IssueWriteSerializer::default(),
        })
    }

    fn build_basic_auth(email: &str, api_token: &str) -> String {
        let raw = format!("{email}:{api_token}");
        let encoded = base64::engine::general_purpose::STANDARD.encode(raw.as_bytes());
        format!("Basic {encoded}")
    }

    fn read_bounded_bytes(
        mut response: reqwest::blocking::Response,
        max_bytes: usize,
    ) -> AppResult<Vec<u8>> {
        if let Some(len) = response.content_length() {
            if len > max_bytes as u64 {
                return Err(AppError::new(
                    AppErrorCode::InvalidInput,
                    ErrorGuidance::RetryExplicitly,
                    "Jira response exceeded maximum allowed size bound.",
                    None,
                ));
            }
        }
        let mut buf = Vec::new();
        let limit = (max_bytes as u64).saturating_add(1);
        response
            .by_ref()
            .take(limit)
            .read_to_end(&mut buf)
            .map_err(|_| {
                AppError::new(
                    AppErrorCode::NetworkUnavailable,
                    ErrorGuidance::RetryExplicitly,
                    "Failed reading Jira HTTP response body.",
                    None,
                )
            })?;
        if buf.len() > max_bytes {
            return Err(AppError::new(
                AppErrorCode::InvalidInput,
                ErrorGuidance::RetryExplicitly,
                "Jira response exceeded maximum allowed size bound.",
                None,
            ));
        }
        Ok(buf)
    }

    fn map_http_error(status: u16) -> AppError {
        match status {
            401 => AppError::new(
                AppErrorCode::AuthRejected,
                ErrorGuidance::Reconnect,
                "Jira rejected credentials (HTTP 401).",
                None,
            ),
            403 => AppError::new(
                AppErrorCode::Forbidden,
                ErrorGuidance::CheckStorageOrPermissions,
                "Jira denied access to this resource (HTTP 403).",
                None,
            ),
            404 => AppError::new(
                AppErrorCode::InvalidInput,
                ErrorGuidance::FixInput,
                "Requested Jira resource was not found (HTTP 404).",
                None,
            ),
            409 => AppError::new(
                AppErrorCode::Conflict,
                ErrorGuidance::ResolveConflict,
                "Jira reported a resource conflict (HTTP 409).",
                None,
            ),
            429 => AppError::new(
                AppErrorCode::RateLimited,
                ErrorGuidance::RetryExplicitly,
                "Jira rate limit reached (HTTP 429).",
                None,
            ),
            300..=399 => AppError::new(
                AppErrorCode::Forbidden,
                ErrorGuidance::Reconnect,
                "Jira endpoint attempted a redirect; redirects are blocked to protect credentials.",
                None,
            ),
            _ => AppError::new(
                AppErrorCode::NetworkUnavailable,
                ErrorGuidance::RetryExplicitly,
                format!("Jira returned unexpected HTTP status {status}."),
                None,
            ),
        }
    }

    /// Executes a bounded, read-only GET request with automatic 429/5xx retries.
    pub fn get_json(
        &self,
        base_url: &str,
        api_path: &str,
        email: &str,
        api_token: &str,
    ) -> AppResult<(u16, Value, u32)> {
        let valid_base = validate_jira_base_url(base_url, self.config.allow_loopback_synthetic)?;
        validate_jira_api_path(api_path)?;
        let _permit = self.concurrency.acquire().map_err(|e| {
            AppError::new(
                AppErrorCode::InternalError,
                ErrorGuidance::RetryExplicitly,
                e,
                None,
            )
        })?;
        let url = format!("{valid_base}{api_path}");
        let auth_header = Self::build_basic_auth(email, api_token);

        let mut attempt: u32 = 0;
        loop {
            let resp_res = self
                .client
                .get(&url)
                .header("Authorization", &auth_header)
                .header("Accept", "application/json")
                .send();

            match resp_res {
                Ok(resp) => {
                    let status = resp.status().as_u16();
                    if (300..=399).contains(&status) {
                        return Err(Self::map_http_error(status));
                    }
                    if is_retryable_read_status(status) && attempt < self.config.max_read_retries {
                        let retry_after = resp
                            .headers()
                            .get("retry-after")
                            .and_then(|v| v.to_str().ok());
                        let wait_secs = parse_retry_after_secs(retry_after, attempt);
                        attempt += 1;
                        let sleep_ms = wait_secs.saturating_mul(self.config.retry_backoff_scale_ms);
                        if sleep_ms > 0 {
                            thread::sleep(Duration::from_millis(sleep_ms));
                        }
                        continue;
                    }
                    if !(200..=299).contains(&status) {
                        return Err(Self::map_http_error(status));
                    }
                    let bytes = Self::read_bounded_bytes(resp, self.config.max_response_bytes)?;
                    let json: Value = serde_json::from_slice(&bytes).map_err(|_| {
                        AppError::new(
                            AppErrorCode::InvalidInput,
                            ErrorGuidance::RetryExplicitly,
                            "Jira returned invalid JSON payload.",
                            None,
                        )
                    })?;
                    return Ok((status, json, attempt));
                }
                Err(err) => {
                    if attempt < self.config.max_read_retries
                        && (err.is_timeout() || err.is_connect())
                    {
                        attempt += 1;
                        let sleep_ms =
                            u64::from(attempt).saturating_mul(self.config.retry_backoff_scale_ms);
                        if sleep_ms > 0 {
                            thread::sleep(Duration::from_millis(sleep_ms));
                        }
                        continue;
                    }
                    return Err(AppError::new(
                        AppErrorCode::NetworkUnavailable,
                        ErrorGuidance::RetryExplicitly,
                        if err.is_timeout() {
                            "Jira read request timed out."
                        } else {
                            "Jira endpoint could not be reached."
                        },
                        None,
                    ));
                }
            }
        }
    }

    /// Executes an explicitly authorized POST/PUT/DELETE mutation with ZERO automatic retries.
    /// Timeout, disconnect, 408, any 5xx or an unreadable success response returns
    /// `ProviderMutationOutcome::NeedsChecking`. An `Err` means nothing was sent.
    #[allow(clippy::too_many_arguments)]
    pub fn send_authorized_mutation(
        &self,
        connection_id: &str,
        issue_key: &str,
        method: reqwest::Method,
        base_url: &str,
        api_path: &str,
        email: &str,
        api_token: &str,
        body: Option<&Value>,
        auth: &WriteAuthorizationToken,
    ) -> AppResult<ProviderMutationOutcome> {
        auth.validate()?;
        let valid_base = validate_jira_base_url(base_url, self.config.allow_loopback_synthetic)?;
        validate_jira_api_path(api_path)?;

        let issue_lock = self
            .write_serializer
            .lock_for(connection_id, issue_key)
            .map_err(|e| {
                AppError::new(
                    AppErrorCode::InternalError,
                    ErrorGuidance::RetryExplicitly,
                    e,
                    None,
                )
            })?;
        let _issue_guard = issue_lock.lock().map_err(|_| {
            AppError::new(
                AppErrorCode::InternalError,
                ErrorGuidance::RetryExplicitly,
                "Issue mutation lock poisoned.",
                None,
            )
        })?;
        let _permit = self.concurrency.acquire().map_err(|e| {
            AppError::new(
                AppErrorCode::InternalError,
                ErrorGuidance::RetryExplicitly,
                e,
                None,
            )
        })?;

        let url = format!("{valid_base}{api_path}");
        let auth_header = Self::build_basic_auth(email, api_token);
        let mut req = self
            .client
            .request(method, &url)
            .header("Authorization", &auth_header)
            .header("Accept", "application/json");
        if let Some(json_body) = body {
            req = req.json(json_body);
        }

        // ZERO automatic retries on writes (even on 429 or timeout).
        match req.send() {
            Ok(resp) => {
                let status = resp.status().as_u16();
                if (200..=299).contains(&status) {
                    // The write already happened: a bad body is an unknown outcome, never an error.
                    let Ok(bytes) = Self::read_bounded_bytes(resp, self.config.max_response_bytes)
                    else {
                        return Ok(ProviderMutationOutcome::NeedsChecking {
                            reason:
                                "Jira accepted the write but its response could not be read; reconcile before retrying."
                                    .to_owned(),
                        });
                    };
                    let remote_id = serde_json::from_slice::<Value>(&bytes)
                        .ok()
                        .and_then(|v| v.get("id").and_then(Value::as_str).map(str::to_owned))
                        .unwrap_or_default();
                    Ok(ProviderMutationOutcome::Confirmed {
                        remote_worklog_id: remote_id,
                    })
                } else if status == 408 || status >= 500 {
                    // A gateway can fail after Jira has committed the write.
                    Ok(ProviderMutationOutcome::NeedsChecking {
                        reason: format!(
                            "Jira returned HTTP {status}; the write may have been applied. Reconcile before retrying."
                        ),
                    })
                } else {
                    Ok(ProviderMutationOutcome::Rejected {
                        error: Self::map_http_error(status),
                    })
                }
            }
            Err(_) => Ok(ProviderMutationOutcome::NeedsChecking {
                reason:
                    "Write outcome unknown after timeout or disconnect; reconcile before retrying."
                        .to_owned(),
            }),
        }
    }
}
