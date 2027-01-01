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
    db_path: std::path::PathBuf,
}

pub(crate) fn fixture(label: &str, base_url: &str) -> Fixture {
    let path = std::env::temp_dir().join(format!("wls-pub-{label}-{}.sqlite3", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let (storage, _) =
        AppStorage::initialize(path.clone()).unwrap_or_else(|e| panic!("storage: {e}"));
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
        db_path: path,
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

fn worklog_page() -> String {
    json!({"total": 1, "worklogs": [{"id": "900", "author": {"accountId": "user-1"},
        "started": "2026-11-03T09:00:00.000+0000", "timeSpentSeconds": 7200}]})
    .to_string()
}

impl Fixture {
    /// Stages a 2h Jira worklog split 1h + 1h and runs it against the scripted server.
    fn split(&self) -> Result<crate::jira_service::SplitExecutionOutcome, String> {
        let baseline = json!({"remoteWorklogId": "900", "itemKey": ISSUE,
            "startedUtc": "2026-11-03T09:00:00.000+0000", "durationSecs": 7200, "description": ""})
        .to_string();
        let (_, first, second) = self
            .storage
            .stage_remote_worklog_split(
                &self.profile_id,
                &self.connection_id,
                ISSUE,
                &baseline,
                7200,
                "1h",
                "first",
                "1h",
                "second",
                "2026-11-03T09:00",
                "UTC",
            )
            .unwrap_or_else(|e| panic!("staged split: {e}"));
        let hash = |part: &worklog_core::workspace::LocalWorklogRecord| {
            worklog_core::publication::compute_approval_hash(
                &part.local_id,
                part.revision,
                &self.connection_id,
                ISSUE,
                &part.start_utc,
                part.duration_secs,
                &part.description,
            )
        };
        self.service.execute_split_group(
            &self.storage,
            &self.profile_id,
            &self.connection_id,
            ISSUE,
            &first.local_id,
            first.revision,
            &hash(&first),
            &second.local_id,
            second.revision,
            &hash(&second),
        )
    }

    fn rows(&self, sql: &str) -> Vec<String> {
        let conn = rusqlite::Connection::open(&self.db_path)
            .unwrap_or_else(|e| panic!("open database: {e}"));
        let mut statement = conn.prepare(sql).unwrap_or_else(|e| panic!("prepare: {e}"));
        let rows = statement
            .query_map([], |row| row.get::<_, String>(0))
            .unwrap_or_else(|e| panic!("query: {e}"));
        rows.map(|row| row.unwrap_or_else(|e| panic!("row: {e}")))
            .collect()
    }
}

#[test]
fn split_steps_survive_a_restart() {
    let base = server(vec![
        ("200 OK", worklog_page()),
        ("201 Created", json!({"id": "901"}).to_string()),
        ("502 Bad Gateway", String::new()),
    ]);
    let f = fixture("split-steps", &base);
    assert!(f.split().is_ok());
    let _reopened =
        AppStorage::initialize(f.db_path.clone()).unwrap_or_else(|e| panic!("restart: {e}"));
    assert_eq!(
        f.rows(
            "SELECT step_index || ':' || step_kind || ':' || state || ':' || remote_worklog_id
             FROM publication_operation_steps ORDER BY step_index"
        ),
        [
            "1:create_second_part:confirmed:901",
            "2:update_original:unknown:900"
        ]
    );
}

#[test]
fn a_conflict_survives_a_restart() {
    let base = server(vec![(
        "200 OK",
        json!({"total": 0, "worklogs": []}).to_string(),
    )]);
    let f = fixture("split-conflict", &base);
    assert!(f.split().is_ok());
    let _reopened =
        AppStorage::initialize(f.db_path.clone()).unwrap_or_else(|e| panic!("restart: {e}"));
    let saved = f.rows("SELECT base_version || comparison_json FROM conflicts");
    assert_eq!(saved.len(), 1);
    assert!(saved[0].contains("\"900\"") && saved[0].contains("\"kind\""));
}
