//! Runs parts of the examples against a mock server.

use serde_json::{json, Value};
use threatflux_anthropic_sdk::{AnthropicError, Client, Config, Result};
use wiremock::{
    matchers::{body_partial_json, method, path, path_regex},
    Mock, MockServer, ResponseTemplate,
};

#[allow(dead_code)]
#[path = "../examples/analytics_cost_report.rs"]
mod analytics_cost_report;
#[allow(dead_code)]
#[path = "../examples/batch_processing.rs"]
mod batch_processing;
#[allow(dead_code)]
#[path = "../examples/managed_agent_session.rs"]
mod managed_agent_session;
// Brings in the tests that this example holds.
#[allow(dead_code)]
#[path = "../examples/token_usage_tracker.rs"]
mod token_usage_tracker;

const EVENTS: &str = "/v1/sessions/sesn_1/events";

/// The documented session, with the given status.
fn session(status: &str) -> ResponseTemplate {
    let operations: Vec<Value> =
        serde_json::from_str(include_str!("fixtures/reference/managed_agents.json")).unwrap();
    let mut session = operations
        .into_iter()
        .find(|operation| operation["operation"] == "sessions.create")
        .unwrap()["response"]
        .take();
    session["id"] = json!("sesn_1");
    session["status"] = json!(status);
    ResponseTemplate::new(200).set_body_json(session)
}

fn refusal(message: &str) -> ResponseTemplate {
    ResponseTemplate::new(400).set_body_json(json!({
        "type": "error",
        "error": {"type": "invalid_request_error", "message": message}
    }))
}

/// A server whose session streams `last_event` and answers as given.
async fn server(
    last_event: &Value,
    question: ResponseTemplate,
    archive: ResponseTemplate,
) -> MockServer {
    let server = MockServer::start().await;
    let event = last_event["type"].as_str().unwrap();
    let stream = format!("event: {event}\ndata: {last_event}\n\n");
    let post = |route: &str| Mock::given(method("POST")).and(path(route));
    post("/v1/sessions")
        .respond_with(session("idle"))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("{EVENTS}/stream")))
        .respond_with(ResponseTemplate::new(200).set_body_raw(stream, "text/event-stream"))
        .mount(&server)
        .await;
    post(EVENTS)
        .and(body_partial_json(
            json!({"events": [{"type": "user.message"}]}),
        ))
        .respond_with(question)
        .mount(&server)
        .await;
    post("/v1/sessions/sesn_1/archive")
        .respond_with(archive)
        .expect(1)
        .mount(&server)
        .await;
    server
}

async fn mount_status(server: &MockServer, status: &str) {
    Mock::given(method("GET"))
        .and(path_regex("^/v1/sessions/sesn_1$"))
        .respond_with(session(status))
        .mount(server)
        .await;
}

async fn run(server: &MockServer) -> (Result<()>, String) {
    let config = Config::new("sk-ant-test")
        .unwrap()
        .with_base_url(server.uri().parse().unwrap());
    let mut out = Vec::new();
    let result =
        managed_agent_session::run(&Client::new(config), "agent_1", "env_1", &mut out).await;
    (result, String::from_utf8(out).unwrap())
}

fn message(result: Result<()>) -> String {
    match result.unwrap_err() {
        AnthropicError::Api { message, .. } => message,
        other => panic!("not an API error: {other:?}"),
    }
}

fn accepted() -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({"data": []}))
}

fn idle(stop_reason: Value) -> Value {
    json!({"type": "session.status_idle", "id": "sevt_2",
        "processed_at": "2026-04-01T00:00:02Z", "stop_reason": stop_reason})
}

#[tokio::test]
async fn a_tool_request_is_reported_as_unanswered_and_the_session_archived() {
    let event = idle(json!({"type": "requires_action", "event_ids": ["sevt_1"]}));
    let server = server(&event, accepted(), session("idle")).await;
    mount_status(&server, "idle").await;
    let (result, out) = run(&server).await;
    result.unwrap();
    assert_eq!(
        out,
        "Session sesn_1\n\
         The agent waits for an answer to sevt_1.\n\
         This example ends here without answering the tool request.\n\
         Session archived\n"
    );
}

#[tokio::test]
async fn a_failed_send_still_archives_and_keeps_its_error() {
    let event = idle(json!({"type": "end_turn"}));
    for (archive, expected) in [
        (session("idle"), "Session sesn_1\nSession archived\n"),
        (refusal("archive failed"), "Session sesn_1\n"),
    ] {
        let server = server(&event, refusal("send failed"), archive).await;
        mount_status(&server, "idle").await;
        let (result, out) = run(&server).await;
        assert_eq!(message(result), "send failed");
        assert_eq!(out, expected);
    }
}

#[tokio::test]
async fn a_run_that_ends_early_is_an_error_and_still_archives() {
    let cases = [
        (
            idle(json!({"type": "retries_exhausted"})),
            "RetriesExhausted",
        ),
        (idle(json!({"type": "budget_reached"})), "BudgetReached"),
        (
            json!({"type": "session.status_terminated", "id": "sevt_2",
                "processed_at": "2026-04-01T00:00:02Z"}),
            "session ended before",
        ),
        // The stream ends after this event.
        (
            json!({"type": "session.status_running", "id": "sevt_1",
                "processed_at": "2026-04-01T00:00:01Z"}),
            "closed before",
        ),
    ];
    for (event, expected) in cases {
        let server = server(&event, accepted(), session("idle")).await;
        mount_status(&server, "idle").await;
        let (result, out) = run(&server).await;
        let error = result.unwrap_err().to_string();
        assert!(error.contains(expected), "{error}");
        assert_eq!(out, "Session sesn_1\nSession archived\n");
    }
}

#[test]
fn a_long_batch_answer_is_marked_as_cut() {
    for character in ["a", "é", "🦀"] {
        let whole = character.repeat(100);
        assert_eq!(batch_processing::preview(&whole), whole);
        assert_eq!(
            batch_processing::preview(&character.repeat(101)),
            format!("{whole}... (truncated)")
        );
    }
}

#[tokio::test]
async fn a_failed_archive_is_an_error_by_itself() {
    let event = idle(json!({"type": "end_turn"}));
    let server = server(&event, accepted(), refusal("archive failed")).await;
    mount_status(&server, "idle").await;
    assert_eq!(message(run(&server).await.0), "archive failed");
}

#[tokio::test]
async fn an_agent_that_still_works_is_stopped_before_archiving() {
    let broken = json!({"type": "error",
        "error": {"type": "api_error", "message": "stream failed"}});
    let server = server(&broken, accepted(), session("idle")).await;
    Mock::given(method("GET"))
        .and(path_regex("^/v1/sessions/sesn_1$"))
        .respond_with(session("running"))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    mount_status(&server, "idle").await;
    Mock::given(method("POST"))
        .and(path(EVENTS))
        .and(body_partial_json(
            json!({"events": [{"type": "user.interrupt"}]}),
        ))
        .respond_with(accepted())
        .expect(1)
        .mount(&server)
        .await;
    let (result, _) = run(&server).await;
    assert!(
        matches!(result, Err(AnthropicError::Stream(_))),
        "{result:?}"
    );
    let requests = server.received_requests().await.unwrap();
    let position =
        |matches: &dyn Fn(&wiremock::Request) -> bool| requests.iter().position(matches).unwrap();
    let stop = position(&|request| String::from_utf8_lossy(&request.body).contains("interrupt"));
    let status = position(&|request| request.url.path() == "/v1/sessions/sesn_1");
    assert!(stop < status, "a slow status must not delay the stop");
}

#[test]
fn a_batch_counts_as_ended_only_when_its_status_says_so() {
    let note = |status: &str| {
        let batch = serde_json::from_value(json!({
            "id": "msgbatch_1", "type": "message_batch", "processing_status": status,
            "request_counts": {"processing": 0, "succeeded": 0, "errored": 0, "canceled": 1, "expired": 0},
            "created_at": "2026-12-30T10:00:00Z", "expires_at": "2026-12-31T10:00:00Z",
            "ended_at": null, "archived_at": null, "results_url": null,
            "cancel_initiated_at": "2026-12-30T10:00:01Z"
        }));
        batch_processing::cancellation_note(&batch.unwrap())
    };
    for status in ["in_progress", "canceling"] {
        let note = note(status);
        assert!(
            note.contains("Cancellation requested: msgbatch_1"),
            "{note}"
        );
    }
    let note = note("ended");
    assert!(note.contains("Batch ended: msgbatch_1"), "{note}");
}

#[test]
fn a_missing_id_is_named_before_anything_starts() {
    for missing in [None, Some(String::new()), Some(" ".to_owned())] {
        let error = managed_agent_session::required("ANTHROPIC_AGENT_ID", missing).unwrap_err();
        assert_eq!(
            error,
            "Set ANTHROPIC_AGENT_ID to an existing ID. No session was started."
        );
    }
    let id = managed_agent_session::required("ANTHROPIC_AGENT_ID", Some("agent_1".to_owned()));
    assert_eq!(id.unwrap(), "agent_1");
}

/// The output of the cost report for these daily buckets.
async fn cost_report(data: Value) -> String {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": data, "has_more": false, "next_page": null,
            "data_refreshed_at": "2026-12-31T00:00:00Z", "organization_id": "org_1"})))
        .expect(1)
        .mount(&server)
        .await;
    let config = Config::new("sk-ant-test")
        .unwrap()
        .with_admin_key("sk-ant-admin-test")
        .with_base_url(server.uri().parse().unwrap());
    let today = "2026-12-31T00:00:00Z".parse().unwrap();
    let mut out = Vec::new();
    analytics_cost_report::run(&Client::new(config), today, &mut out)
        .await
        .unwrap();
    String::from_utf8(out).unwrap()
}

#[tokio::test]
async fn a_cost_report_without_costs_says_so() {
    let day = |results: Value| {
        json!({"starting_at": "2026-12-30T00:00:00Z", "ending_at": "2026-12-31T00:00:00Z",
            "results": results})
    };
    for data in [json!([]), json!([day(json!([]))])] {
        assert_eq!(
            cost_report(data).await,
            "No costs from 2026-12-24T00:00:00Z to 2026-12-31T00:00:00Z.\n"
        );
    }

    let operations: Vec<Value> =
        serde_json::from_str(include_str!("fixtures/reference/organization.json")).unwrap();
    let documented = operations
        .iter()
        .find(|operation| operation["operation"] == "organization.analytics.cost_report.list")
        .unwrap();
    let mut row = documented["response"]["data"][0]["results"][0].clone();
    row["product"] = json!("api");
    row["amount"] = json!("4311.75");
    row["currency"] = json!("USD");
    let report = cost_report(json!([day(json!([])), day(json!([row]))])).await;
    assert_eq!(report, "2026-12-30T00:00:00Z\n  api: 4311.75 cents (USD)\n");
}
