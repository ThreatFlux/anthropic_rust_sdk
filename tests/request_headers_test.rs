//! Custom headers whose names differ only in case.

use serde_json::{json, Value};
use threatflux_anthropic_sdk::{
    models::{batch::BatchRequestItem, MessageBatchCreateRequest},
    oauth::{OAuthAdminClient, OAuthConfig},
    types::HttpMethod,
    AnthropicError, ApiVersion, Client, Config, MessageRequest, RequestOptions, TokenCountRequest,
};
use wiremock::{matchers::any, Mock, MockServer, ResponseTemplate};

const NEW: &str = "2026-10-21";
const OLD: &str = "2023-06-01";

async fn server() -> MockServer {
    let server = MockServer::start().await;
    let reply = json!({
        "id": "msg_1", "type": "message", "role": "assistant", "model": "claude-opus-5-6",
        "content": [], "stop_reason": "end_turn", "stop_sequence": null,
        "usage": {"input_tokens": 1, "output_tokens": 1}
    });
    Mock::given(any())
        .respond_with(ResponseTemplate::new(200).set_body_json(reply))
        .mount(&server)
        .await;
    server
}

fn config(server: &MockServer) -> Config {
    Config::new("sk-ant-test")
        .unwrap()
        .with_base_url(server.uri().parse().unwrap())
        .with_api_version(ApiVersion::V2026_10_21)
}

/// The 2026-10-21 version refuses the temperature.
fn request() -> MessageRequest {
    MessageRequest::new()
        .model("claude-opus-5-6")
        .max_tokens(16)
        .add_user_message("Hello")
        .temperature(0.2)
}

/// Options whose public map was filled directly.
fn direct(headers: &[(&str, &str)]) -> RequestOptions {
    let mut options = RequestOptions::new();
    for (name, value) in headers {
        options.headers.insert((*name).into(), (*value).into());
    }
    options
}

async fn sent(server: &MockServer, header: &str) -> Vec<String> {
    let requests = server.received_requests().await.unwrap();
    requests
        .iter()
        .map(|request| request.headers[header].to_str().unwrap().to_owned())
        .collect()
}

#[tokio::test]
async fn the_last_version_set_is_the_one_checked_and_sent() {
    let server = server().await;
    let api = Client::new(config(&server)).messages();
    for (first, second) in [
        ("anthropic-version", "Anthropic-Version"),
        ("Anthropic-Version", "anthropic-version"),
    ] {
        let older = RequestOptions::new()
            .with_header(first, NEW)
            .with_header(second, OLD);
        assert_eq!(older.headers.len(), 1);
        api.create(request(), Some(older)).await.unwrap();

        let newer = RequestOptions::new()
            .with_header(first, OLD)
            .with_header(second, NEW);
        let error = api.create(request(), Some(newer)).await.unwrap_err();
        assert!(error.to_string().contains("no temperature parameter"));
    }
    assert_eq!(sent(&server, "anthropic-version").await, [OLD, OLD]);
}

#[tokio::test]
async fn a_map_with_two_values_for_a_header_is_refused() {
    let server = server().await;
    let client = Client::new(config(&server));
    let refused = |error: AnthropicError| {
        let error = error.to_string();
        assert!(
            error.contains("anthropic-version is set to two values"),
            "{error}"
        );
    };
    let mut oauth = OAuthConfig::default();
    oauth.base_url = server.uri().parse().unwrap();
    let names = ["anthropic-version", "Anthropic-Version"];
    for (first, second) in [(NEW, OLD), (OLD, NEW)] {
        let options = || Some(direct(&[(names[0], first), (names[1], second)]));
        let messages = client.messages();
        refused(messages.create(request(), options()).await.unwrap_err());
        let stream = messages.create_stream(request(), options()).await;
        refused(stream.err().unwrap());
        let count = TokenCountRequest::new()
            .model("claude-opus-5-6")
            .add_user_message("Hello");
        refused(messages.count_tokens(count, options()).await.unwrap_err());
        let batch = MessageBatchCreateRequest::new().add_request("a", "claude-opus-5-6", "Hi", 16);
        let batches = client.message_batches();
        refused(batches.create(batch, options()).await.unwrap_err());
        // Nothing here checks the version, so the check when it is sent has to.
        refused(client.models().get("m", options()).await.unwrap_err());

        let admin = OAuthAdminClient::new("sk-ant-oat01-test", oauth.clone()).unwrap();
        let path = "/organizations/service_accounts";
        let result = admin
            .request::<Value>(HttpMethod::Get, path, None, options())
            .await;
        refused(result.unwrap_err());
    }
    assert!(server.received_requests().await.unwrap().is_empty());

    // The same value twice leaves nothing to decide.
    let twice = direct(&[(names[0], OLD), (names[1], OLD)]);
    client
        .messages()
        .create(request(), Some(twice))
        .await
        .unwrap();
    assert_eq!(sent(&server, "anthropic-version").await, [OLD]);
}

#[tokio::test]
async fn the_profile_of_a_request_replaces_the_header_of_its_options() {
    let server = server().await;
    let api = Client::new(config(&server)).messages();
    let mut request = request();
    request.temperature = None;
    request.user_profile_id = Some("uprof_request".into());
    let options = RequestOptions::new().with_header("Anthropic-User-Profile-Id", "uprof_options");
    api.create(request, Some(options)).await.unwrap();
    assert_eq!(
        sent(&server, "anthropic-user-profile-id").await,
        ["uprof_request"]
    );
}

/// Every spelling of 2026-10-21 that a server reads as that version.
fn spellings() -> [ApiVersion; 5] {
    [
        ApiVersion::V2026_10_21,
        ApiVersion::Unknown(NEW.into()),
        "2026-10-21 ".into(),
        "\t2026-10-21".into(),
        ApiVersion::Unknown(" 2026-10-21\t ".into()),
    ]
}

#[tokio::test]
async fn the_configured_version_is_checked_as_it_is_sent() {
    let server = server().await;
    for version in spellings() {
        let client = Client::new(config(&server).with_api_version(version.clone()));
        let refused = |error: AnthropicError| {
            let error = error.to_string();
            assert!(
                error.contains("no temperature parameter"),
                "{version:?}: {error}"
            );
        };
        let messages = client.messages();
        refused(messages.create(request(), None).await.unwrap_err());
        refused(messages.create_stream(request(), None).await.err().unwrap());
        let item = BatchRequestItem::new("a", request());
        let batch = MessageBatchCreateRequest::new().add_request_item(item);
        let result = client.message_batches().create(batch, None).await;
        refused(result.unwrap_err());
    }
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn a_padded_version_is_sent_without_the_padding() {
    let server = server().await;
    let mut plain = request();
    plain.temperature = None;
    for version in spellings() {
        let api = Client::new(config(&server).with_api_version(version)).messages();
        api.create(plain.clone(), None).await.unwrap();
    }
    let api = Client::new(config(&server)).messages();
    // Padding makes no second value, and an override is trimmed like the rest.
    let padded = [
        ("anthropic-version", OLD),
        ("Anthropic-Version", " 2023-06-01\t"),
    ];
    api.create(request(), Some(direct(&padded))).await.unwrap();

    // Only spaces and tabs are padding. Anything else is part of the value.
    let odd = Client::new(config(&server).with_api_version("2026-10-21\n")).messages();
    let error = odd.create(plain, None).await.unwrap_err();
    assert!(error.to_string().contains("Invalid API version"), "{error}");
    assert_eq!(
        sent(&server, "anthropic-version").await,
        [NEW, NEW, NEW, NEW, NEW, OLD]
    );
}
