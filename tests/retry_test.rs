//! How the client retries, against the documented error responses.

use serde_json::{json, Value};
use std::time::{Duration, Instant};
use threatflux_anthropic_sdk::{types::HttpMethod, AnthropicError, Client, Config, Result};
use wiremock::{matchers::any, Mock, MockServer, ResponseTemplate};

fn client(server: &MockServer) -> Client {
    let config = Config::new("sk-ant-test")
        .unwrap()
        .with_base_url(server.uri().parse().unwrap());
    Client::new(config)
}

fn failure(status: u16, kind: &str) -> ResponseTemplate {
    ResponseTemplate::new(status).set_body_json(json!({
        "type": "error",
        "error": {"type": kind, "message": "Try later"},
        "request_id": "req_011CSHoEeqs5C35K2UUqR7Fy"
    }))
}

/// Answer the first request with `first` and later ones with success.
async fn call_after(first: ResponseTemplate) -> (Result<Value>, usize, Client) {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(first)
        .up_to_n_times(1)
        .mount(&server)
        .await;
    let success = ResponseTemplate::new(200)
        .insert_header("anthropic-ratelimit-tokens-remaining", "80000")
        .set_body_json(json!({"ok": true}));
    Mock::given(any())
        .respond_with(success)
        .mount(&server)
        .await;
    let client = client(&server);
    let result = client.request(HttpMethod::Get, "/models", None, None).await;
    let requests = server.received_requests().await.unwrap().len();
    (result, requests, client)
}

#[tokio::test]
async fn overloaded_and_conflicting_requests_are_retried() {
    for (status, kind) in [(529, "overloaded_error"), (409, "conflict_error")] {
        let (result, requests, client) = call_after(failure(status, kind)).await;
        assert!(result.is_ok(), "{status}: {result:?}");
        assert_eq!(requests, 2);
        let limits = client
            .rate_limits()
            .expect("limits from the second response");
        assert_eq!(limits.tokens.remaining, Some(80_000));
    }
}

#[tokio::test]
async fn retry_after_sets_the_wait() {
    let first = failure(429, "rate_limit_error").insert_header("retry-after", "1");
    let started = Instant::now();
    let (result, requests, _) = call_after(first).await;
    assert!(result.is_ok());
    assert_eq!(requests, 2);
    assert!(started.elapsed() >= Duration::from_secs(1));
}

#[tokio::test]
async fn a_wait_longer_than_the_retry_budget_is_left_to_the_caller() {
    let first = failure(429, "rate_limit_error").insert_header("retry-after", "3600");
    let (result, requests, _) = call_after(first).await;
    let error = result.unwrap_err();
    assert_eq!(error.retry_after(), Some(Duration::from_secs(3600)));
    assert_eq!(error.request_id(), Some("req_011CSHoEeqs5C35K2UUqR7Fy"));
    assert_eq!(requests, 1);
}

#[tokio::test]
async fn x_should_retry_overrides_the_status() {
    let first = failure(500, "api_error").insert_header("x-should-retry", "false");
    let (result, requests, _) = call_after(first).await;
    assert!(matches!(
        result,
        Err(AnthropicError::Api { status: 500, .. })
    ));
    assert_eq!(requests, 1);

    let first = failure(400, "invalid_request_error").insert_header("x-should-retry", "true");
    let (result, requests, _) = call_after(first).await;
    assert!(result.is_ok());
    assert_eq!(requests, 2);
}

#[tokio::test]
async fn retry_after_ms_wins_over_whole_seconds() {
    let first = failure(429, "rate_limit_error")
        .insert_header("retry-after-ms", "700")
        .insert_header("retry-after", "3600");
    let started = Instant::now();
    let (result, requests, _) = call_after(first).await;
    assert!(result.is_ok());
    assert_eq!(requests, 2);
    assert!(started.elapsed() >= Duration::from_millis(700));
}

#[tokio::test]
async fn a_long_wait_is_found_past_a_broken_header_and_as_a_date() {
    for wait in ["3600", "Thu, 31 Dec 2099 23:59:59 GMT"] {
        let first = failure(429, "rate_limit_error")
            .insert_header("retry-after-ms", "-1")
            .insert_header("retry-after", wait);
        let (result, requests, _) = call_after(first).await;
        let error = result.unwrap_err();
        assert!(error.retry_after() >= Some(Duration::from_secs(3600)));
        assert_eq!(requests, 1, "{wait}");
    }
}

#[tokio::test]
async fn a_zero_retry_after_still_backs_off() {
    let first = failure(429, "rate_limit_error").insert_header("retry-after", "0");
    let started = Instant::now();
    let (result, requests, _) = call_after(first).await;
    assert!(result.is_ok());
    assert_eq!(requests, 2);
    assert!(started.elapsed() >= Duration::from_millis(100));
}
