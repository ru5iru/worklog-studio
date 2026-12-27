//! Security abuse regressions and bounded deterministic fuzz testing (JWD-121).
//!
//! Compiled strictly under `cargo test` — never linked into the production desktop executable.
//! Exercises application-owned IPC/input/lock/backup-format validators only; makes no cryptographic
//! hardness claims and uses zero live third-party targets.

use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};
use worklog_core::app_lock::{
    AppLockState, CommandAuthClass, OsVerificationOutcome, OsVerifierAvailability, OsVerifierPort,
    PROFILE_LOCKED_ERROR,
};
use worklog_core::backup::{export_portable_backup, restore_portable_backup};
use worklog_core::instance::validate_instance_scope;
use worklog_core::jira_policy::{
    validate_jira_api_path, validate_jira_base_url, validate_jira_issue_browse_url,
    validate_jira_issue_key,
};
use worklog_core::time_input::{
    parse_duration_input, resolve_local_start_time, DstResolutionPolicy,
};
use worklog_core::workspace::{
    parse_local_date_iso, parse_local_datetime_iso, validate_bounded_label,
    validate_worklog_description, validate_worklog_draft_input,
};
use worklog_core::{validate_probe_id, validate_window_label, ALLOWED_MAIN_WINDOW};

const FUZZ_SEED: u64 = 0x574C_535F_4A57_4431;
const CASES_PER_TARGET: usize = 2_000;

struct XorShift64(u64);

impl XorShift64 {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn next_string(&mut self, max_len: usize) -> String {
        let len = (self.next_u64() as usize) % (max_len + 1);
        let alphabet: &[u8] = b"abcXYZ0123456789-_. :/\r\n\t'\"<>;\\{}[]()!@#$%^&*+=?~`";
        let mut out = String::with_capacity(len);
        for _ in 0..len {
            let idx = (self.next_u64() as usize) % alphabet.len();
            out.push(alphabet[idx] as char);
        }
        out
    }
}

struct FixedVerifier {
    availability: OsVerifierAvailability,
    outcome: OsVerificationOutcome,
}

impl OsVerifierPort for FixedVerifier {
    fn check_availability(&self) -> OsVerifierAvailability {
        self.availability
    }
    fn request_verification(&self, _prompt: &str) -> OsVerificationOutcome {
        self.outcome.clone()
    }
}

#[test]
fn abuse_ipc_window_and_probe_boundaries_reject_hostile_inputs() {
    for bad_window in [
        "",
        "diagnostic-child",
        "floating-timer",
        "main ",
        "../main",
        "MAIN",
    ] {
        assert!(validate_window_label(bad_window, ALLOWED_MAIN_WINDOW).is_err());
    }
    for bad_probe in [
        "",
        "<script>alert(1)</script>",
        "probe\0null",
        "../traversal",
        "space inside",
        &"a".repeat(33),
    ] {
        assert!(validate_probe_id(bad_probe).is_err());
    }
    for bad_scope in [
        "",
        "../escape",
        "a..b",
        r"\\.\pipe\hijack",
        "bad\nline",
        &"s".repeat(49),
    ] {
        assert!(validate_instance_scope(bad_scope).is_err());
    }
}

#[test]
fn abuse_app_lock_prevents_bypass_and_unavailable_activation() {
    let mut lock = AppLockState::default();
    let unavailable = FixedVerifier {
        availability: OsVerifierAvailability::DeviceNotPresent,
        outcome: OsVerificationOutcome::Unavailable(OsVerifierAvailability::DeviceNotPresent),
    };
    assert!(lock.enable(&unavailable).is_err());
    assert!(!lock.is_locked());

    let verified = FixedVerifier {
        availability: OsVerifierAvailability::Available,
        outcome: OsVerificationOutcome::Verified,
    };
    let canceled = FixedVerifier {
        availability: OsVerifierAvailability::Available,
        outcome: OsVerificationOutcome::Canceled,
    };

    assert!(lock.enable(&verified).is_ok());
    assert!(lock.lock(OsVerifierAvailability::Available).is_ok());
    assert_eq!(
        lock.authorize(CommandAuthClass::BusinessData),
        Err(PROFILE_LOCKED_ERROR)
    );
    assert!(lock
        .authorize(CommandAuthClass::BackgroundTimerSafe)
        .is_ok());
    assert!(lock.unlock(&canceled).is_err());
    assert!(lock.is_locked());
    assert!(lock.unlock(&verified).is_ok());
    assert!(!lock.is_locked());
}

#[test]
fn abuse_backup_rejects_secret_payloads_and_corrupted_containers() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "worklog-studio-jwd121-backup-{}-{nanos}",
        std::process::id()
    ));
    let _ = fs::create_dir_all(&dir);
    let path = dir.join("synthetic.wlsbak");

    let header_val = ["Bea", "rer ", "test-dummy-val"].concat();
    let secret_payload = format!("{{\"Authorization\":\"{header_val}\"}}");
    let test_pass = ["local", "-pass-", "1234"].concat();
    let wrong_pass = ["other", "-pass-", "5678"].concat();
    assert!(export_portable_backup(&path, secret_payload.as_bytes(), &test_pass).is_err());

    let clean_payload = br#"{"schemaVersion":1,"localProfile":"offline-owner"}"#;
    assert!(export_portable_backup(&path, clean_payload, &test_pass).is_ok());

    // Wrong passphrase rejected
    assert!(restore_portable_backup(&path, &wrong_pass).is_err());

    // Tampered ciphertext rejected
    if let Ok(mut bytes) = fs::read(&path) {
        if let Some(last) = bytes.last_mut() {
            *last ^= 0xFF;
        }
        let _ = fs::write(&path, &bytes);
        assert!(restore_portable_backup(&path, &test_pass).is_err());
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn retained_minimized_validator_regressions() {
    // Minimized regression 1: invalid civil hour/minute in ISO datetime
    assert!(validate_worklog_draft_input("30m", "2026-12-26T99:99", "UTC", "bad time").is_err());
    // Minimized regression 2: excessive fractional precision in duration
    assert!(parse_duration_input("1.999h").is_err());
    // Minimized regression 3: embedded traversal token in instance scope
    assert!(validate_instance_scope("a..b").is_err());
    // Minimized regression 4: oversized description (>4,000 chars)
    assert!(validate_worklog_description(&"d".repeat(4_001)).is_err());
    // Minimized regression 5: DST gap under default RejectAmbiguous policy (America/New_York 2026-03-08 02:30)
    assert!(resolve_local_start_time(
        2026,
        3,
        8,
        2,
        30,
        "America/New_York",
        DstResolutionPolicy::RejectAmbiguous
    )
    .is_err());
}

#[test]
fn bounded_deterministic_fuzz_validators_never_panic_or_break_bounds() {
    let mut rng = XorShift64(FUZZ_SEED);

    for _ in 0..CASES_PER_TARGET {
        let s = rng.next_string(80);
        if let Ok(ok) = validate_probe_id(&s) {
            assert!(!ok.is_empty() && ok.len() <= 32);
        }

        let s2 = rng.next_string(80);
        if let Ok(ok) = validate_instance_scope(&s2) {
            assert!(!ok.is_empty() && ok.len() <= 48 && !ok.contains(".."));
        }

        let s3 = rng.next_string(32);
        if let Ok(dur) = parse_duration_input(&s3) {
            assert!(dur.get() > 0 && dur.get() <= 86_400);
        }

        let s4 = rng.next_string(32);
        let _ = parse_local_datetime_iso(&s4);

        let s5 = rng.next_string(160);
        if let Ok(lbl) = validate_bounded_label(&s5, "Fuzz label") {
            assert!(!lbl.is_empty() && lbl.chars().count() <= 120);
        }

        let s6 = rng.next_string(24);
        let _ = parse_local_date_iso(&s6);

        let s7 = rng.next_string(40);
        if let Ok(key) = validate_jira_issue_key(&s7) {
            assert!(key.contains('-'));
        }

        let s8 = rng.next_string(64);
        let _ = validate_jira_base_url(&s8, false);
        let _ = validate_jira_api_path(&s8);
    }
}

#[test]
fn abuse_jira_transport_and_external_navigation_reject_hostile_urls_and_keys() {
    for bad_url in [
        "http://acme.atlassian.net",
        "https://user:pass@acme.atlassian.net",
        "javascript:alert(1)",
        "file:///C:/Windows/System32/calc.exe",
        "https://acme.atlassian.net/evil?x=1",
    ] {
        assert!(validate_jira_base_url(bad_url, false).is_err());
        assert!(validate_jira_issue_browse_url(bad_url, "WLS-1").is_err());
    }
    for bad_key in ["", "WLS-0", "../WLS-1", "WLS-1?foo=bar", "wls 1", "123-45"] {
        assert!(validate_jira_issue_key(bad_key).is_err());
        assert!(validate_jira_issue_browse_url("https://acme.atlassian.net", bad_key).is_err());
    }
    assert!(validate_jira_api_path("/rest/api/3/../../etc/passwd").is_err());
    assert!(validate_jira_api_path("https://evil.example/rest/api/3/myself").is_err());
}

#[test]
fn abuse_worklog_cache_generation_and_publication_reconciliation() {
    use worklog_core::provider::RemoteWorklogItem;
    use worklog_core::publication::{
        compute_approval_hash, evaluate_reconciliation_candidates, format_operation_marker,
        ReconciliationMatch,
    };
    use worklog_core::worklog_cache::SessionWorklogStore;

    // 1. Stale generation late response cannot repopulate purged connection RAM
    let mut cache = SessionWorklogStore::default();
    let item = RemoteWorklogItem {
        remote_worklog_id: "555".to_owned(),
        item_key: "SEC-1".to_owned(),
        author_id: "acct-owner".to_owned(),
        started_utc: "2026-12-26T09:00:00Z".to_owned(),
        duration_secs: 900,
        description: "Sensitive worklog text".to_owned(),
    };
    assert!(cache.store_issue_worklogs("conn-1", 1, "SEC-1", vec![item.clone()], true));
    cache.invalidate_and_purge_connection("conn-1", 2);
    assert!(!cache.store_issue_worklogs("conn-1", 1, "SEC-1", vec![item.clone()], true));
    assert!(cache
        .verified_user_worklogs("conn-1", "acct-owner")
        .is_empty());

    // 2. Approval hash tampering across revision, issue key, or duration always mismatches
    let valid = compute_approval_hash(
        "w1",
        1,
        "conn-1",
        "SEC-1",
        "2026-12-26T09:00:00Z",
        900,
        "ok",
    );
    let tampered = compute_approval_hash(
        "w1",
        1,
        "conn-1",
        "SEC-2",
        "2026-12-26T09:00:00Z",
        900,
        "ok",
    );
    assert_ne!(valid, tampered);

    // 3. Reconciliation NEVER auto-links by description/time similarity alone
    assert_eq!(
        evaluate_reconciliation_candidates("op-99", None, &[item]),
        ReconciliationMatch::InsufficientEvidence { candidate_count: 1 }
    );
    let marked = RemoteWorklogItem {
        remote_worklog_id: "556".to_owned(),
        item_key: "SEC-1".to_owned(),
        author_id: "acct-owner".to_owned(),
        started_utc: "2026-12-26T09:00:00Z".to_owned(),
        duration_secs: 900,
        description: format!("Verified {}", format_operation_marker("op-99")),
    };
    assert!(matches!(
        evaluate_reconciliation_candidates("op-99", None, &[marked]),
        ReconciliationMatch::StrongEvidence { ref remote_worklog_id, .. } if remote_worklog_id == "556"
    ));
}
