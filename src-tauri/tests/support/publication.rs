//! Publication safety tests against a scripted loopback Jira (JWD-152 onwards).

use super::*;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::time::Duration;

const ISSUE: &str = "WLS-1";

/// Serves one scripted `(status line, body)` per request on loopback.
pub(crate) fn server(responses: Vec<(&'static str, String)>) -> String {
    recording_server(responses).0
}

/// As `server`, also keeping each request line so a test can assert what was sent.
pub(crate) fn recording_server(
    responses: Vec<(&'static str, String)>,
) -> (String, std::sync::Arc<Mutex<Vec<String>>>) {
    let listener =
        TcpListener::bind("127.0.0.1:0").unwrap_or_else(|e| panic!("bind loopback: {e}"));
    let address = listener
        .local_addr()
        .unwrap_or_else(|e| panic!("local address: {e}"));
    let seen = std::sync::Arc::new(Mutex::new(Vec::new()));
    let log = std::sync::Arc::clone(&seen);
    std::thread::spawn(move || {
        for (status, body) in responses {
            let Ok((mut stream, _)) = listener.accept() else {
                return;
            };
            let mut request = [0u8; 4096];
            let read = stream.read(&mut request).unwrap_or(0);
            if let (Ok(mut log), Some(line)) = (
                log.lock(),
                String::from_utf8_lossy(&request[..read]).lines().next(),
            ) {
                log.push(line.to_owned());
            }
            let _ = stream.write_all(
                format!(
                    "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",
                    body.len()
                )
                .as_bytes(),
            );
        }
    });
    (format!("http://127.0.0.1:{}", address.port()), seen)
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

fn page(items: &[(&str, u32)]) -> String {
    let worklogs: Vec<_> = items
        .iter()
        .map(|(id, secs)| {
            json!({"id": id, "author": {"accountId": "user-1"},
                "started": "2026-11-03T09:00:00.000+0000", "timeSpentSeconds": secs})
        })
        .collect();
    json!({"total": worklogs.len(), "worklogs": worklogs}).to_string()
}

impl Fixture {
    /// The unresolved operation for the original (`true`) or the new part (`false`).
    fn unresolved(&self, original: bool) -> String {
        let test = if original { "IS NOT NULL" } else { "IS NULL" };
        self.rows(&format!(
            "SELECT op.operation_id FROM publication_operations op
             JOIN pending_changes pc USING(change_id)
             WHERE op.state = 'unknown' AND pc.base_payload_json {test}"
        ))
        .pop()
        .unwrap_or_else(|| panic!("no unresolved operation"))
    }

    fn drafts(&self) -> Vec<String> {
        self.rows(
            "SELECT pc.change_kind || ':' || lw.duration_secs FROM pending_changes pc
             JOIN local_worklogs lw USING(local_id) ORDER BY 1",
        )
    }

    fn link(&self, operation_id: &str, remote_id: &str) -> Result<String, String> {
        self.service
            .reconcile_link_confirmed(&self.storage, &self.profile_id, operation_id, remote_id)
            .map(|receipt| receipt.remote_worklog_id)
    }

    fn not_applied(&self, operation_id: &str) -> Result<(), String> {
        self.storage
            .reconcile_mark_not_applied(&self.profile_id, operation_id)
    }
}

#[test]
fn an_unknown_first_step_links_only_the_new_part() {
    for via_original in [true, false] {
        let both = page(&[("900", 7200), ("901", 3600)]);
        let base = server(vec![
            ("200 OK", worklog_page()),
            ("502 Bad Gateway", String::new()),
            ("200 OK", both.clone()),
            ("200 OK", both),
        ]);
        let f = fixture(&format!("step1-{via_original}"), &base);
        assert!(f.split().is_ok());
        let op = f.unresolved(via_original);
        assert!(
            f.link(&op, "900").is_err(),
            "the original is not the new part"
        );
        assert_eq!(f.link(&op, "901"), Ok("901".to_owned()));
        // The original still holds 2h in Jira, so its 1h remainder must stay to publish.
        assert_eq!(f.drafts(), ["update:3600"]);
        assert!(!f.operation_states().iter().any(|s| s == "unknown"));
    }
}

#[test]
fn an_unknown_first_step_marked_not_applied_keeps_both_parts() {
    let base = server(vec![
        ("200 OK", worklog_page()),
        ("502 Bad Gateway", String::new()),
    ]);
    let f = fixture("step1-none", &base);
    assert!(f.split().is_ok());
    assert_eq!(f.not_applied(&f.unresolved(false)), Ok(()));
    assert_eq!(f.drafts(), ["split:3600", "split:3600"]);
    assert_eq!(f.operation_states(), ["rejected", "rejected"]);
}

#[test]
fn a_confirmed_second_part_cannot_be_marked_not_applied() {
    let base = server(vec![
        ("200 OK", worklog_page()),
        ("502 Bad Gateway", String::new()),
    ]);
    let f = fixture("step1-confirmed", &base);
    assert!(f.split().is_ok());
    let op = f.unresolved(true);
    assert_eq!(
        f.storage
            .record_operation_step(&op, 1, "create_second_part", Some("901"), "confirmed"),
        Ok(())
    );
    assert!(f.not_applied(&op).is_err_and(|e| e.contains("901")));
}

#[test]
fn a_rejected_first_step_changes_nothing() {
    let base = server(vec![
        ("200 OK", worklog_page()),
        ("400 Bad Request", String::new()),
    ]);
    let f = fixture("step1-rejected", &base);
    assert!(f.split().is_ok());
    assert_eq!(f.drafts(), ["split:3600", "split:3600"]);
    assert_eq!(f.operation_states(), ["rejected", "rejected"]);
}

#[test]
fn an_unknown_second_step_not_applied_leaves_the_original_to_shorten() {
    let (base, requests) = recording_server(vec![
        ("200 OK", worklog_page()),
        ("201 Created", json!({"id": "901"}).to_string()),
        ("502 Bad Gateway", String::new()),
        ("200 OK", page(&[("900", 7200), ("901", 3600)])),
        ("200 OK", page(&[("900", 7200), ("901", 3600)])),
        ("200 OK", page(&[("900", 7200), ("901", 3600)])),
        // The remaining-estimate lookup that precedes an update.
        ("404 Not Found", String::new()),
        ("200 OK", json!({"id": "900"}).to_string()),
    ]);
    let f = fixture("step2-none", &base);
    assert!(f.split().is_ok());
    let op = f.unresolved(true);
    assert!(f.link(&op, "901").is_err(), "901 is the new part");
    assert!(f.link(&op, "900").is_err(), "900 was not shortened");
    assert_eq!(f.not_applied(&op), Ok(()));
    assert_eq!(f.drafts(), ["update:3600"]);

    let local = f.rows("SELECT local_id FROM local_worklogs");
    let draft = f
        .storage
        .list_worklogs(&f.profile_id)
        .unwrap_or_else(|e| panic!("drafts: {e}"))
        .into_iter()
        .find(|d| d.local_id == local[0])
        .unwrap_or_else(|| panic!("remainder draft"));
    let hash = worklog_core::publication::compute_approval_hash(
        &draft.local_id,
        draft.revision,
        &f.connection_id,
        ISSUE,
        &draft.start_utc,
        draft.duration_secs,
        &draft.description,
    );
    assert!(f
        .service
        .publish_staged_edit(
            &f.storage,
            &f.profile_id,
            &draft.local_id,
            draft.revision,
            &f.connection_id,
            ISSUE,
            &hash,
        )
        .is_ok());
    let sent = requests.lock().map(|r| r.clone()).unwrap_or_default();
    assert!(
        sent.last()
            .is_some_and(|line| line.starts_with("PUT ") && line.contains("adjustEstimate=leave")),
        "{sent:?}"
    );
}

#[test]
fn an_applied_second_step_links_the_original_only() {
    let done = page(&[("900", 3600), ("901", 3600)]);
    let base = server(vec![
        ("200 OK", worklog_page()),
        ("201 Created", json!({"id": "901"}).to_string()),
        ("502 Bad Gateway", String::new()),
        ("200 OK", done.clone()),
        ("200 OK", done),
    ]);
    let f = fixture("step2-applied", &base);
    assert!(f.split().is_ok());
    let op = f.unresolved(true);
    let check = f
        .service
        .check_reconciliation_candidates(&f.storage, &f.profile_id, &op)
        .unwrap_or_else(|e| panic!("check: {e}"));
    assert!(matches!(
        check.1,
        worklog_core::publication::ReconciliationMatch::StrongEvidence { ref remote_worklog_id, .. }
            if remote_worklog_id == "900"
    ));
    assert_eq!(f.link(&op, "900"), Ok("900".to_owned()));
    assert!(f.drafts().is_empty());
}

#[test]
fn linking_needs_an_unresolved_operation_and_a_remote_id() {
    let base = server(vec![("502 Bad Gateway", String::new())]);
    let f = fixture("link-guard", &base);
    let draft = f.draft();
    assert!(f.publish(&draft).is_ok());
    let op = f.unresolved(false);
    assert!(f.link(&op, "  ").is_err());
    assert_eq!(f.not_applied(&op), Ok(()));
    assert!(f.link(&op, "901").is_err(), "already resolved");
    assert_eq!(f.drafts().len(), 1);
}
