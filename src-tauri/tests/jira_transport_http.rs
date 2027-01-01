//! Synthetic local HTTP integration tests for bounded Jira transport (JWD-008).
//!
//! Runs strictly under `cargo test` — never compiled into the production executable.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use worklog_core::contracts::AppErrorCode;
use worklog_core::provider::{ProviderMutationOutcome, WriteAuthorizationToken};
use worklog_studio_lib::jira_transport::{JiraTransport, JiraTransportConfig};

fn fast_test_transport() -> JiraTransport {
    let cfg = JiraTransportConfig {
        timeout: Duration::from_millis(600),
        max_response_bytes: 1024,
        max_read_retries: 2,
        retry_backoff_scale_ms: 10,
        allow_loopback_synthetic: true,
    };
    JiraTransport::new(cfg).unwrap_or_else(|e| panic!("transport init: {e}"))
}

fn spawn_scripted_server(responses: Vec<(String, u64)>) -> (String, Arc<AtomicUsize>) {
    let listener =
        TcpListener::bind("127.0.0.1:0").unwrap_or_else(|e| panic!("bind loopback: {e}"));
    let addr = listener
        .local_addr()
        .unwrap_or_else(|e| panic!("local addr: {e}"));
    let hits = Arc::new(AtomicUsize::new(0));
    let hits_clone = Arc::clone(&hits);

    thread::spawn(move || {
        for (raw_resp, delay_ms) in responses {
            if let Ok((mut stream, _)) = listener.accept() {
                hits_clone.fetch_add(1, Ordering::SeqCst);
                let mut req_buf = [0u8; 2048];
                let _ = stream.read(&mut req_buf);
                if delay_ms > 0 {
                    thread::sleep(Duration::from_millis(delay_ms));
                }
                let _ = stream.write_all(raw_resp.as_bytes());
                let _ = stream.flush();
            }
        }
    });

    (format!("http://127.0.0.1:{}", addr.port()), hits)
}

#[test]
fn read_retries_on_429_and_503_then_succeeds() {
    let (base, hits) = spawn_scripted_server(vec![
        (
            "HTTP/1.1 429 Too Many Requests\r\nRetry-After: 1\r\nContent-Length: 0\r\n\r\n"
                .to_owned(),
            0,
        ),
        (
            "HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\n\r\n".to_owned(),
            0,
        ),
        (
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 19\r\n\r\n{\"accountId\":\"u-1\"}"
                .to_owned(),
            0,
        ),
    ]);
    let transport = fast_test_transport();
    let res = transport.get_json(&base, "/rest/api/3/myself", "user@example.com", "tok");
    assert!(res.is_ok());
    if let Ok((status, json, retries)) = res {
        assert_eq!(status, 200);
        assert_eq!(retries, 2);
        assert_eq!(json["accountId"], "u-1");
    }
    assert_eq!(hits.load(Ordering::SeqCst), 3);
}

#[test]
fn redirects_and_oversized_responses_are_rejected() {
    let (redir_base, _) = spawn_scripted_server(vec![(
        "HTTP/1.1 302 Found\r\nLocation: https://evil.example/steal\r\nContent-Length: 0\r\n\r\n"
            .to_owned(),
        0,
    )]);
    let transport = fast_test_transport();
    let redir_err = transport.get_json(&redir_base, "/rest/api/3/myself", "u@e.com", "tok");
    assert!(matches!(redir_err, Err(ref e) if e.code == AppErrorCode::Forbidden));

    let big_body = "x".repeat(2048);
    let (big_base, _) = spawn_scripted_server(vec![(
        format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            big_body.len(),
            big_body
        ),
        0,
    )]);
    let big_err = transport.get_json(&big_base, "/rest/api/3/myself", "u@e.com", "tok");
    assert!(matches!(big_err, Err(ref e) if e.code == AppErrorCode::InvalidInput));
}

#[test]
fn write_never_retries_on_429_and_timeout_returns_needs_checking() {
    let auth = WriteAuthorizationToken {
        local_id: "wlg-1".to_owned(),
        expected_revision: 1,
        approval_hash: "hash-1".to_owned(),
        attempt_id: "att-1".to_owned(),
    };
    let transport = fast_test_transport();

    // 429 on write -> Rejected immediately, hit count MUST stay 1 (zero automatic retry!)
    let (rl_base, rl_hits) = spawn_scripted_server(vec![(
        "HTTP/1.1 429 Too Many Requests\r\nContent-Length: 0\r\n\r\n".to_owned(),
        0,
    )]);
    let rl_res = transport.send_authorized_mutation(
        "conn-1",
        "WLS-1",
        reqwest::Method::POST,
        &rl_base,
        "/rest/api/3/issue/WLS-1/worklog",
        "u@e.com",
        "tok",
        None,
        &auth,
    );
    assert!(matches!(
        rl_res,
        Ok(ProviderMutationOutcome::Rejected { ref error }) if error.code == AppErrorCode::RateLimited
    ));
    assert_eq!(rl_hits.load(Ordering::SeqCst), 1);

    // Timeout after send -> NeedsChecking, hit count MUST stay 1!
    let (slow_base, slow_hits) = spawn_scripted_server(vec![(
        "HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n{}".to_owned(),
        1200,
    )]);
    let slow_res = transport.send_authorized_mutation(
        "conn-1",
        "WLS-1",
        reqwest::Method::POST,
        &slow_base,
        "/rest/api/3/issue/WLS-1/worklog",
        "u@e.com",
        "tok",
        None,
        &auth,
    );
    assert!(matches!(
        slow_res,
        Ok(ProviderMutationOutcome::NeedsChecking { .. })
    ));
    assert_eq!(slow_hits.load(Ordering::SeqCst), 1);
}

#[test]
fn ambiguous_write_responses_need_checking_and_client_errors_are_rejected() {
    let auth = WriteAuthorizationToken {
        local_id: "wlg-1".to_owned(),
        expected_revision: 1,
        approval_hash: "hash-1".to_owned(),
        attempt_id: "att-1".to_owned(),
    };
    let transport = fast_test_transport();
    let send = |response: &str| {
        let (base, _) = spawn_scripted_server(vec![(response.to_owned(), 0)]);
        transport.send_authorized_mutation(
            "conn-1",
            "WLS-1",
            reqwest::Method::POST,
            &base,
            "/rest/api/3/issue/WLS-1/worklog",
            "u@e.com",
            "tok",
            None,
            &auth,
        )
    };
    for response in [
        "HTTP/1.1 408 Request Timeout\r\nContent-Length: 0\r\n\r\n",
        "HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\n\r\n",
        "HTTP/1.1 502 Bad Gateway\r\nContent-Length: 0\r\n\r\n",
        "HTTP/1.1 504 Gateway Timeout\r\nContent-Length: 0\r\n\r\n",
        // Success status whose body is cut off.
        "HTTP/1.1 201 Created\r\nContent-Length: 100\r\n\r\n{",
    ] {
        assert!(
            matches!(
                send(response),
                Ok(ProviderMutationOutcome::NeedsChecking { .. })
            ),
            "{response}"
        );
    }
    assert!(matches!(
        send("HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\n\r\n"),
        Ok(ProviderMutationOutcome::Rejected { .. })
    ));
}
