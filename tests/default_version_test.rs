//! The API version that is sent when nobody chooses one, and how to choose the older.

use serde_json::{json, Value};
use threatflux_anthropic_sdk::{
    builders::{BatchBuilder, ParameterBuilder},
    config::models::{HAIKU_4_5, SONNET_4_6},
    types::HttpMethod,
    ApiVersion, Client, Config, MessageBuilder, MessageRequest, OAuthAdminClient, OAuthConfig,
    RequestOptions,
};
use wiremock::{matchers::any, Mock, MockServer, Request, ResponseTemplate};

const LATEST: &str = "2026-10-21";
const OLDER: &str = "2023-06-01";

async fn server(reply: Value) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(200).set_body_json(reply))
        .mount(&server)
        .await;
    server
}

async fn message_server() -> MockServer {
    server(json!({
        "id": "msg_1", "type": "message", "role": "assistant", "model": SONNET_4_6,
        "content": [], "stop_reason": "end_turn", "stop_sequence": null,
        "usage": {"input_tokens": 1, "output_tokens": 1}
    }))
    .await
}

/// A configuration that names no API version.
fn config(server: &MockServer) -> Config {
    Config::new("sk-ant-test")
        .unwrap()
        .with_base_url(server.uri().parse().unwrap())
}

fn version(request: &Request) -> &str {
    request.headers["anthropic-version"].to_str().unwrap()
}

fn sampling(body: &Value) -> [bool; 3] {
    ["temperature", "top_p", "top_k"].map(|name| body.get(name).is_some())
}

#[test]
fn every_default_names_the_latest_version() {
    assert_eq!(threatflux_anthropic_sdk::API_VERSION, LATEST);
    assert_eq!(threatflux_anthropic_sdk::client::API_VERSION, LATEST);
    assert_eq!(ApiVersion::default().as_str(), LATEST);
    assert_eq!(Config::default().api_version.as_str(), LATEST);
    assert_eq!(Config::new("key").unwrap().api_version.as_str(), LATEST);
    assert_eq!(OAuthConfig::default().api_version.as_str(), LATEST);
}

#[tokio::test]
async fn a_client_sends_the_latest_version_unless_told_otherwise() {
    let server = message_server().await;
    let request = MessageRequest::new().add_user_message("Hello");
    let older = RequestOptions::new().with_header("anthropic-version", OLDER);

    let latest = Client::new(config(&server));
    latest
        .messages()
        .create(request.clone(), None)
        .await
        .unwrap();
    latest
        .messages()
        .create(request.clone(), Some(older))
        .await
        .unwrap();
    let pinned = Client::new(config(&server).with_api_version(ApiVersion::V2023_06_01));
    pinned.messages().create(request, None).await.unwrap();

    let requests = server.received_requests().await.unwrap();
    let sent: Vec<_> = requests.iter().map(version).collect();
    assert_eq!(sent, [LATEST, OLDER, OLDER]);
}

#[tokio::test]
async fn oauth_administration_follows_its_own_configuration() {
    let server = server(json!({"data": []})).await;
    let mut config = OAuthConfig::default();
    config.base_url = server.uri().parse().unwrap();
    let mut pinned = config.clone();
    pinned.api_version = " 2023-06-01\t".into();
    let older = RequestOptions::new().with_header("Anthropic-Version", OLDER);
    for (config, options) in [
        (config.clone(), None),
        (config.clone(), Some(older)),
        (pinned, None),
    ] {
        let client = OAuthAdminClient::new("sk-ant-oat01-test", config).unwrap();
        let path = "/organizations/service_accounts";
        let _: Value = client
            .request(HttpMethod::Get, path, None, options)
            .await
            .unwrap();
    }
    let requests = server.received_requests().await.unwrap();
    let sent: Vec<_> = requests.iter().map(version).collect();
    assert_eq!(sent, [LATEST, OLDER, OLDER]);

    config.api_version = "2026-10-21\n".into();
    let client = OAuthAdminClient::new("sk-ant-oat01-test", config).unwrap();
    let error = client
        .request::<Value>(HttpMethod::Get, "/organizations/users", None, None)
        .await
        .unwrap_err();
    assert!(error.to_string().contains("Invalid API version"), "{error}");
}

#[tokio::test]
async fn a_preset_works_under_both_versions() {
    let server = message_server().await;
    for model in [SONNET_4_6, HAIKU_4_5] {
        let preset = MessageBuilder::new()
            .model(model)
            .creative()
            .user("Hi")
            .build_validated()
            .unwrap();
        for api_version in [ApiVersion::V2026_10_21, ApiVersion::V2023_06_01] {
            let client = Client::new(config(&server).with_api_version(api_version));
            client
                .messages()
                .create(preset.clone(), None)
                .await
                .unwrap();
        }
    }
    for pair in server.received_requests().await.unwrap().chunks(2) {
        let bodies: Vec<Value> = pair.iter().map(|sent| sent.body_json().unwrap()).collect();
        assert_eq!(sampling(&bodies[0]), [false, false, false]);
        assert_eq!(sampling(&bodies[1]), [true, true, false]);
        assert_eq!(bodies[0]["max_tokens"], 2000);
        assert!(bodies[1].get("preset_sampling").is_none());
    }
}

#[tokio::test]
async fn a_batch_of_presets_is_accepted_by_default() {
    let server = server(json!({
        "id": "msgbatch_01", "type": "message_batch", "processing_status": "in_progress",
        "request_counts": {"processing": 1, "succeeded": 0, "errored": 0, "canceled": 0, "expired": 0},
        "ended_at": null, "created_at": "2026-12-29T12:00:00Z", "expires_at": "2026-12-30T12:00:00Z",
        "archived_at": null, "cancel_initiated_at": null, "results_url": null
    }))
    .await;
    let batch = BatchBuilder::new()
        .add_creative("a", SONNET_4_6, "Hi", 100)
        .add_analytical("b", HAIKU_4_5, "Hi", 100)
        .build_validated()
        .unwrap();
    let client = Client::new(config(&server));
    client.message_batches().create(batch, None).await.unwrap();
    let requests = server.received_requests().await.unwrap();
    assert_eq!(version(&requests[0]), LATEST);
    let body: Value = requests[0].body_json().unwrap();
    for item in body["requests"].as_array().unwrap() {
        assert_eq!(sampling(&item["params"]), [false, false, false]);
    }
}

#[tokio::test]
async fn a_value_you_set_is_refused_and_never_dropped() {
    let server = message_server().await;
    let messages = Client::new(config(&server)).messages();
    let preset = || {
        MessageBuilder::new()
            .model(SONNET_4_6)
            .creative()
            .user("Hi")
    };
    // The preset's own numbers count as yours once you set them.
    let mut changed = preset().build();
    changed.temperature = Some(0.5);
    for (request, name) in [
        (preset().temperature(0.9).build(), "temperature"),
        (preset().build().temperature(0.9), "temperature"),
        (changed, "temperature"),
        (preset().top_p(0.95).build(), "top_p"),
        (preset().build().top_p(0.95), "top_p"),
        (preset().top_k(5).build(), "top_k"),
    ] {
        let error = messages.create(request, None).await.unwrap_err();
        let expected = format!("no {name} parameter; leave it out or use 2023-06-01");
        assert!(error.to_string().contains(&expected), "{error}");
    }
    assert!(server.received_requests().await.unwrap().is_empty());
}
