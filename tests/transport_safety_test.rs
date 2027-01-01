//! What a request keeps to itself, and settings that must not stop it.

use futures::StreamExt;
use serde_json::{json, Value};
use std::time::Duration;
use threatflux_anthropic_sdk::{
    models::{completion::CompletionRequest, message::OutputEffort},
    utils::rate_limit::{RateLimitConfig, RateLimiter},
    AnthropicError, Client, Config, MessageBuilder, MessageRequest,
};
use wiremock::{
    matchers::{method, path},
    Mock, MockServer, ResponseTemplate,
};

fn client(server: &MockServer) -> Client {
    let config = Config::new("sk-ant-test").unwrap();
    Client::new(config.with_base_url(server.uri().parse().unwrap()))
}

async fn mount(server: &MockServer, route: &str, reply: ResponseTemplate) {
    Mock::given(path(route))
        .respond_with(reply)
        .mount(server)
        .await;
}

fn redirect(to: String) -> ResponseTemplate {
    ResponseTemplate::new(307).insert_header("location", to)
}

#[tokio::test]
async fn a_redirect_does_not_take_the_key_to_another_server() {
    let (server, other) = (MockServer::start().await, MockServer::start().await);
    mount(
        &server,
        "/v1/models/a",
        redirect(format!("{}/v1/models/a", other.uri())),
    )
    .await;

    let error = client(&server).models().get("a", None).await.unwrap_err();
    assert_eq!(error.status_code(), Some(307));
    assert!(other.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn a_redirect_within_the_server_is_followed_up_to_a_limit() {
    let server = MockServer::start().await;
    mount(&server, "/v1/models/a", redirect("/v1/models/b".into())).await;
    let model = json!({"id": "b", "type": "model", "display_name": "B"});
    mount(
        &server,
        "/v1/models/b",
        ResponseTemplate::new(200).set_body_json(model),
    )
    .await;
    mount(&server, "/v1/models/c", redirect("/v1/models/c".into())).await;

    let client = client(&server);
    assert_eq!(client.models().get("a", None).await.unwrap().id, "b");
    let options = threatflux_anthropic_sdk::RequestOptions::new().no_retry();
    let error = client.models().get("c", Some(options)).await.unwrap_err();
    assert!(matches!(error, AnthropicError::Http(error) if error.is_redirect()));
}

#[tokio::test]
async fn a_call_for_a_whole_response_never_asks_for_a_stream() {
    let server = MockServer::start().await;
    let message = json!({
        "id": "msg_1", "type": "message", "role": "assistant", "model": "m",
        "content": [], "stop_reason": "end_turn", "stop_sequence": null,
        "usage": {"input_tokens": 1, "output_tokens": 1}
    });
    let completion = json!({
        "id": "compl_1", "type": "completion", "completion": "", "model": "m",
        "stop_reason": "stop_sequence", "stop": null
    });
    for (route, reply) in [("/v1/messages", message), ("/v1/complete", completion)] {
        let reply = ResponseTemplate::new(200).set_body_json(reply);
        mount(&server, route, reply).await;
    }

    let client = client(&server);
    let request = MessageRequest::new().add_user_message("Hi").stream(true);
    client.messages().create(request, None).await.unwrap();
    let request = CompletionRequest::new("\n\nHuman: Hi\n\nAssistant:", 16).stream(true);
    client.completions().create(request, None).await.unwrap();

    for request in server.received_requests().await.unwrap() {
        let body: Value = request.body_json().unwrap();
        assert_eq!(body.get("stream"), None, "{}", request.url);
    }
}

#[tokio::test]
async fn a_session_stream_says_why_it_failed() {
    let cases = [
        (
            r#"{"type":"agent.message","id":"sevt_1","content":[]}"#,
            "missing field `processed_at`",
        ),
        (
            r#"{"type":"error","error":{"type":"overloaded_error","message":"Overloaded"}}"#,
            "Overloaded (overloaded_error)",
        ),
    ];
    for (event, reason) in cases {
        let server = MockServer::start().await;
        let kind = serde_json::from_str::<Value>(event).unwrap()["type"].clone();
        let body = format!("event: {}\ndata: {event}\n\n", kind.as_str().unwrap());
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(200).set_body_raw(body, "text/event-stream"))
            .mount(&server)
            .await;
        let events = client(&server).sessions().events("sesn_1");
        let mut stream = events.stream(None).await.unwrap();
        let error = stream.next().await.unwrap().unwrap_err().to_string();
        assert!(error.contains(reason), "{error}");
        assert!(stream.next().await.is_none());
    }
}

#[test]
fn a_bad_user_agent_is_an_error_and_a_short_timeout_is_not() {
    let config = || Config::new("sk-ant-test").unwrap();
    let error = Client::try_new(config().with_user_agent("a\nb")).err();
    assert!(matches!(error, Some(AnthropicError::Config(_))));
    assert!(Client::try_new(config().with_timeout(Duration::from_millis(500))).is_ok());
    assert!(Client::try_new(config().with_timeout(Duration::ZERO)).is_err());
}

#[test]
fn an_output_schema_keeps_the_effort() {
    let schema = json!({"type": "object"});
    let request = MessageBuilder::new()
        .effort(OutputEffort::Low)
        .output_json_schema(schema.clone())
        .build();
    let config = serde_json::to_value(request.output_config).unwrap();
    assert_eq!(config["effort"], "low");
    assert_eq!(config["format"]["schema"], schema);
}

#[tokio::test]
async fn a_rate_limiter_counts_only_requests_that_waited() {
    let limiter = RateLimiter::per_second(20);
    for _ in 0..2 {
        limiter.acquire().await.unwrap();
    }
    let stats = limiter.stats();
    assert_eq!((stats.total_requests, stats.rate_limited_requests), (2, 1));

    let unlimited = RateLimiter::new(RateLimitConfig::new(10, Duration::ZERO));
    assert!(unlimited.try_acquire().is_ok());
}
