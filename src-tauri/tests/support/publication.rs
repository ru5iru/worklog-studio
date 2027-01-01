//! Publication safety tests against a scripted loopback Jira (JWD-152 onwards).

use super::*;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::time::Duration;

const ISSUE: &str = "WLS-1";

/// Serves one scripted `(status line, body)` per request on loopback.
pub(crate) fn server(responses: Vec<(&'static str, String)>) -> String {
    let listener =
        TcpListener::bind("127.0.0.1:0").unwrap_or_else(|e| panic!("bind loopback: {e}"));
    let address = listener
        .local_addr()
        .unwrap_or_else(|e| panic!("local address: {e}"));
    std::thread::spawn(move || {
        for (status, body) in responses {
            let Ok((mut stream, _)) = listener.accept() else {
                return;
            };
            let mut request = [0u8; 4096];
            let _ = stream.read(&mut request);
            let _ = stream.write_all(
                format!(
                    "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",
                    body.len()
                )
                .as_bytes(),
            );
        }
    });
    format!("http://127.0.0.1:{}", address.port())
}

pub(crate) struct Fixture {
    pub service: JiraServiceState,
    pub storage: AppStorage,
    pub profile_id: String,
    pub connection_id: String,
}

pub(crate) fn fixture(label: &str, base_url: &str) -> Fixture {
    let path = std::env::temp_dir().join(format!("wls-pub-{label}-{}.sqlite3", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let (storage, _) = AppStorage::initialize(path).unwrap_or_else(|e| panic!("storage: {e}"));
    let profile_id = storage
        .create_profile("Synthetic")
        .unwrap_or_else(|e| panic!("profile: {e}"))
        .profile_id;
    let (connection, _) = storage
        .upsert_verified_connection(
            &profile_id,
            "jira",
            base_url,
            "user-1",
            "Synthetic",
            "cred-1",
        )
        .unwrap_or_else(|e| panic!("connection: {e}"));
    let transport = JiraTransport::new(JiraTransportConfig {
        timeout: Duration::from_millis(800),
        max_response_bytes: 64 * 1024,
        max_read_retries: 0,
        retry_backoff_scale_ms: 1,
        allow_loopback_synthetic: true,
    })
    .unwrap_or_else(|e| panic!("transport: {e}"));
    let service = JiraServiceState {
        transport,
        issues: Mutex::new(SessionIssuesStore::default()),
        worklogs: Mutex::new(SessionWorklogStore::default()),
        deleted_undo_buffer: Mutex::new(None),
        synthetic_creds: Some(Mutex::new(HashMap::new())),
    };
    service
        .save_secret("cred-1", "user@example.invalid", "token")
        .unwrap_or_else(|e| panic!("synthetic secret: {e}"));
    Fixture {
        service,
        storage,
        profile_id,
        connection_id: connection.connection_id,
    }
}

impl Fixture {
    fn draft(&self) -> worklog_core::workspace::LocalWorklogRecord {
        self.storage
            .create_worklog_with_destination(
                &self.profile_id,
                None,
                None,
                Some(&self.connection_id),
                Some(ISSUE),
                "1h",
                "2026-11-03T09:00",
                "UTC",
                "work",
            )
            .unwrap_or_else(|e| panic!("draft: {e}"))
    }

    fn publish(
        &self,
        draft: &worklog_core::workspace::LocalWorklogRecord,
    ) -> Result<PublishDraftOutcome, String> {
        let hash = worklog_core::publication::compute_approval_hash(
            &draft.local_id,
            draft.revision,
            &self.connection_id,
            ISSUE,
            &draft.start_utc,
            draft.duration_secs,
            &draft.description,
        );
        self.service.publish_approved_draft(
            &self.storage,
            &self.profile_id,
            &draft.local_id,
            draft.revision,
            &self.connection_id,
            ISSUE,
            &hash,
        )
    }

    pub(crate) fn operation_states(&self) -> Vec<String> {
        self.storage
            .list_pending_operations(&self.profile_id)
            .unwrap_or_else(|e| panic!("operations: {e}"))
            .into_iter()
            .map(|operation| operation.state)
            .collect()
    }
}

#[test]
fn gateway_error_holds_the_draft_and_blocks_a_resend() {
    let base = server(vec![("502 Bad Gateway", String::new())]);
    let f = fixture("gateway", &base);
    let draft = f.draft();
    assert!(matches!(
        f.publish(&draft),
        Ok(PublishDraftOutcome::NeedsChecking { .. })
    ));
    assert_eq!(f.operation_states(), ["unknown"]);
    assert!(f
        .publish(&draft)
        .is_err_and(|e| e.contains("OUTCOME_UNKNOWN")));
}

#[test]
fn a_failure_before_sending_releases_the_claim() {
    // The preflight read for a staged delete fails, so no write is sent.
    let base = server(vec![
        ("500 Internal Server Error", String::new()),
        ("500 Internal Server Error", String::new()),
    ]);
    let f = fixture("preflight", &base);
    let baseline = json!({"remoteWorklogId": "900", "itemKey": ISSUE,
        "startedUtc": "2026-11-03T09:00:00.000+0000", "durationSecs": 3600, "description": ""})
    .to_string();
    let staged = f
        .storage
        .stage_remote_worklog_delete(
            &f.profile_id,
            &f.connection_id,
            ISSUE,
            &baseline,
            3600,
            "2026-11-03T09:00:00.000+0000",
            "",
        )
        .unwrap_or_else(|e| panic!("staged delete: {e}"));
    let hash = worklog_core::publication::compute_approval_hash(
        &staged.local_id,
        staged.revision,
        &f.connection_id,
        ISSUE,
        &staged.start_utc,
        staged.duration_secs,
        &staged.description,
    );
    for _ in 0..2 {
        let result = f.service.publish_staged_edit(
            &f.storage,
            &f.profile_id,
            &staged.local_id,
            staged.revision,
            &f.connection_id,
            ISSUE,
            &hash,
        );
        let Err(error) = result else {
            panic!("preflight failure expected");
        };
        assert!(!error.contains("already active"), "{error}");
    }
    assert!(!f
        .operation_states()
        .iter()
        .any(|s| s == "sending" || s == "unknown"));
}
