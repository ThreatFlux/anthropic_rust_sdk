//! Messages parameters, tools and API versions, against the documented payloads.

use serde_json::{json, Value};
use threatflux_anthropic_sdk::{
    models::{
        batch::BatchRequestItem, common::ContentBlock, message::OutputFormat,
        MessageBatchCreateRequest,
    },
    streaming::message_stream::MessageStream,
    AnthropicError, ApiVersion, BillTo, BillingPolicy, ClearAt, Client, CompactionConfig, Config,
    Message, MessageRequest, OutputConfig, OutputEffort, RequestOptions, Resumption,
    ResumptionState, StopReason, TaskBudget, ThinkingConfig, ThreadConfig, TokenCountRequest, Tool,
    ToolResultStatus,
};
use wiremock::{matchers::any, Mock, MockServer, ResponseTemplate};

fn message_reply() -> Value {
    json!({
        "id": "msg_013Zva2CMHLNnXjNJJKqJ2EF", "type": "message", "role": "assistant",
        "model": "claude-opus-5-6", "content": [{"type": "text", "text": "Hi"}],
        "stop_reason": "end_turn", "stop_sequence": null,
        "usage": {"input_tokens": 10, "output_tokens": 5}
    })
}

async fn server(reply: Value) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(200).set_body_json(reply))
        .mount(&server)
        .await;
    server
}

fn client(server: &MockServer, version: ApiVersion) -> Client {
    let config = Config::new("sk-ant-test")
        .unwrap()
        .with_base_url(server.uri().parse().unwrap())
        .with_api_version(version);
    Client::new(config)
}

/// The JSON body and `anthropic-version` of the only request the server saw.
async fn sent(server: &MockServer) -> (Value, String) {
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 1);
    let version = requests[0].headers["anthropic-version"].to_str().unwrap();
    (requests[0].body_json().unwrap(), version.to_owned())
}

fn request() -> MessageRequest {
    MessageRequest::new()
        .model("claude-opus-5-6")
        .max_tokens(1024)
        .add_user_message("Hello")
}

#[test]
fn toolsets_have_no_name_and_named_tools_keep_theirs() {
    assert_eq!(
        serde_json::to_value(
            Tool::mcp_toolset("calendar")
                .with_config("default_config", json!({"defer_loading": true}))
        )
        .unwrap(),
        json!({"type": "mcp_toolset", "mcp_server_name": "calendar",
               "default_config": {"defer_loading": true}})
    );
    assert_eq!(
        serde_json::to_value(Tool::computer_toolset()).unwrap(),
        json!({"type": "computer_toolset_20260801"})
    );
    assert_eq!(
        serde_json::to_value(Tool::browser_toolset()).unwrap(),
        json!({"type": "browser_toolset_20260801"})
    );
    assert_eq!(
        serde_json::to_value(Tool::advisor("claude-fable-5-2")).unwrap(),
        json!({"type": "advisor_20260301", "name": "advisor", "model": "claude-fable-5-2"})
    );
    assert_eq!(
        serde_json::to_value(Tool::wait()).unwrap(),
        json!({"type": "wait_20261101", "name": "wait"})
    );
    let read: Tool = serde_json::from_value(json!({"type": "computer_toolset_20260801"})).unwrap();
    assert!(read.is_toolset());
    // A custom tool without a name is a mistake that the API should report.
    let unnamed = Tool::new("", "", json!({}));
    assert_eq!(serde_json::to_value(unnamed).unwrap()["name"], "");
}

#[test]
fn async_tool_results_carry_their_status() {
    let block = ContentBlock::tool_result_with_status(
        "toolu_01",
        "Build started",
        ToolResultStatus::Running,
    );
    let wire = json!({"type": "tool_result", "tool_use_id": "toolu_01",
                      "content": "Build started", "status": "running"});
    assert_eq!(serde_json::to_value(&block).unwrap(), wire);
    assert_eq!(serde_json::from_value::<ContentBlock>(wire).unwrap(), block);

    let failed = ContentBlock::tool_result_with_status("t", "No", ToolResultStatus::Failed)
        .with_toolset_name("computer");
    let failed = serde_json::to_value(failed).unwrap();
    assert_eq!(failed["status"], "failed");
    assert!(failed.get("is_error").is_none());
    assert_eq!(failed["toolset_name"], "computer");
}

#[tokio::test]
async fn new_parameters_reach_the_wire() {
    let server = server(message_reply()).await;
    let mut request = request()
        .add_message(
            Message::system("Think harder from here")
                .with_output_config(OutputConfig::new().with_effort(OutputEffort::High))
                .with_clear_at(ClearAt::NextUserMessage),
        )
        .thread(ThreadConfig::after("msg_01"))
        .resumption(Resumption::from_token("resume_abc"))
        .compaction(CompactionConfig::summarize())
        .billing_policy(BillingPolicy::new(BillTo::UserProfile))
        .server_timeout_minutes(30)
        .with_extra("future_parameter", json!({"on": true}));
    request.output_config = Some(OutputConfig {
        task_budget: Some(TaskBudget::tokens(50_000).with_remaining(20_000)),
        ..OutputConfig::default()
    });
    client(&server, ApiVersion::default())
        .messages()
        .create(request, None)
        .await
        .unwrap();
    let (body, version) = sent(&server).await;
    assert_eq!(version, "2023-06-01");
    assert_eq!(
        body,
        json!({
            "model": "claude-opus-5-6",
            "max_tokens": 1024,
            "messages": [
                {"role": "user", "content": [{"type": "text", "text": "Hello"}]},
                {"role": "system", "content": [{"type": "text", "text": "Think harder from here"}],
                 "output_config": {"effort": "high"}, "clear_at": "next_user_message"}
            ],
            "output_config": {"task_budget": {"type": "tokens", "total": 50000, "remaining": 20000}},
            "thread": {"type": "continue", "previous_message_id": "msg_01"},
            "resumption": {"type": "enabled", "token": "resume_abc"},
            "compaction": {"type": "summarize"},
            "billing_policy": {"type": "billing_policy", "bill_to": "user_profile"},
            "server_timeout_minutes": 30,
            "future_parameter": {"on": true}
        })
    );
}

#[tokio::test]
async fn output_format_is_sent_inside_output_config() {
    let format = OutputFormat::json_schema(json!({"type": "object"}));
    let expected =
        json!({"effort": "low", "format": {"type": "json_schema", "schema": {"type": "object"}}});
    let request = request()
        .output_config(OutputConfig::new().with_effort(OutputEffort::Low))
        .output_format(format);

    let messages = server(message_reply()).await;
    client(&messages, ApiVersion::default())
        .messages()
        .create(request.clone(), None)
        .await
        .unwrap();
    let (body, _) = sent(&messages).await;
    assert_eq!(body["output_config"], expected);
    assert!(body.get("output_format").is_none());

    let batches = server(json!({
        "id": "msgbatch_01", "type": "message_batch", "processing_status": "in_progress",
        "request_counts": {"processing": 1, "succeeded": 0, "errored": 0, "canceled": 0, "expired": 0},
        "ended_at": null, "created_at": "2026-12-29T12:00:00Z", "expires_at": "2026-12-30T12:00:00Z",
        "archived_at": null, "cancel_initiated_at": null, "results_url": null
    }))
    .await;
    let mut batch = MessageBatchCreateRequest::new();
    batch
        .requests
        .push(threatflux_anthropic_sdk::models::batch::BatchRequestItem::new("one", request));
    client(&batches, ApiVersion::default())
        .message_batches()
        .create(batch, None)
        .await
        .unwrap();
    let (body, _) = sent(&batches).await;
    assert_eq!(body["requests"][0]["params"]["output_config"], expected);
}

#[tokio::test]
async fn the_2026_version_is_sent_and_its_removed_parameters_are_caught() {
    let server = server(message_reply()).await;
    let api = client(&server, ApiVersion::V2026_10_21).messages();
    let error = api
        .create(request().temperature(0.2), None)
        .await
        .unwrap_err();
    assert!(error.to_string().contains("no temperature parameter"));

    let document: ContentBlock = serde_json::from_value(json!({"type": "document",
        "source": {"type": "text", "media_type": "text/plain", "data": "x"}}))
    .unwrap();
    let message = Message::new(threatflux_anthropic_sdk::Role::Assistant, vec![document]);
    let count = TokenCountRequest::new().add_message(message.clone());
    assert!(api
        .create(request().add_message(message), None)
        .await
        .is_err());
    assert!(api.count_tokens(count, None).await.is_err());

    // One request can use another version than the client.
    let older = RequestOptions::new().with_header("Anthropic-Version", "2023-06-01");
    api.create(request().temperature(0.2), Some(older))
        .await
        .unwrap();
    assert_eq!(sent(&server).await.1, "2023-06-01");
}

#[test]
fn token_counting_refuses_parameters_that_change_the_prompt() {
    let request = request().thread(ThreadConfig::Create);
    let error = TokenCountRequest::from_message(&request).unwrap_err();
    assert!(error.to_string().contains("thread"));
}

/// A stream that ends at the token limit, in the middle of a tool call.
fn cut_off_stream() -> String {
    let events = [
        json!({"type": "message_start", "message": {
            "id": "msg_1", "type": "message", "role": "assistant", "model": "claude-opus-5-6",
            "content": [], "stop_reason": null, "stop_sequence": null,
            "usage": {"input_tokens": 1, "output_tokens": 1}}}),
        json!({"type": "content_block_start", "index": 0,
               "content_block": {"type": "text", "text": ""}}),
        json!({"type": "content_block_delta", "index": 0,
               "delta": {"type": "text_delta", "text": "Done"}}),
        json!({"type": "content_block_stop", "index": 0}),
        json!({"type": "content_block_start", "index": 1,
               "content_block": {"type": "tool_use", "id": "toolu_1", "name": "write", "input": {}}}),
        json!({"type": "content_block_delta", "index": 1,
               "delta": {"type": "input_json_delta", "partial_json": "{\"path\": \"a"}}),
        json!({"type": "content_block_stop", "index": 1, "incomplete": true}),
        json!({"type": "message_delta", "usage": {"output_tokens": 9},
               "delta": {"stop_reason": "max_tokens", "stop_sequence": null, "stop_details":
                   {"type": "max_tokens", "resumption": {"type": "available", "token": "resume_1"}}}}),
        json!({"type": "message_stop"}),
    ];
    events
        .iter()
        .map(|event| {
            format!(
                "event: {}\ndata: {event}\n\n",
                event["type"].as_str().unwrap()
            )
        })
        .collect()
}

#[tokio::test]
async fn a_block_cut_off_at_a_limit_is_kept_apart_from_the_content() {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(
            ResponseTemplate::new(200).set_body_raw(cut_off_stream(), "text/event-stream"),
        )
        .mount(&server)
        .await;
    let stream: MessageStream = client(&server, ApiVersion::default())
        .messages()
        .create_stream(request(), None)
        .await
        .unwrap();
    let message = stream.collect_message().await.unwrap();
    assert_eq!(message.content.len(), 1);
    assert_eq!(
        message.incomplete_content(),
        [
            json!({"type": "incomplete_tool_use", "tool_use_id": "toolu_1",
                "name": "write", "partial_json": "{\"path\": \"a"})
        ]
    );
    let details = message.stop_details.unwrap();
    assert_eq!(details.resumption_token(), Some("resume_1"));
    assert!(matches!(
        details.resumption,
        Some(ResumptionState::Available { .. })
    ));
}

#[test]
fn schema_enforcement_failed_is_a_known_stop_reason() {
    let reason: StopReason = serde_json::from_value(json!("schema_enforcement_failed")).unwrap();
    assert_eq!(reason, StopReason::SchemaEnforcementFailed);
}

/// An extra that shares a field's name would replace the checked value.
#[tokio::test]
async fn extras_cannot_replace_a_field() {
    let server = MockServer::start().await;
    let client = client(&server, ApiVersion::default());
    for name in [
        "stream",
        "temperature",
        "model",
        "thinking",
        "user_profile_id",
    ] {
        let request = request().with_extra(name, json!(false));
        let batch = MessageBatchCreateRequest::new()
            .add_request_item(BatchRequestItem::new("one", request.clone()));
        let errors = [
            client.messages().create(request.clone(), None).await.err(),
            client.messages().create_stream(request, None).await.err(),
            client.message_batches().create(batch, None).await.err(),
        ];
        for error in errors {
            let text = error.expect(name).to_string();
            assert!(text.contains(&format!("`{name}` has a field")), "{text}");
        }
    }
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn a_new_parameter_reaches_messages_and_batches() {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(400))
        .mount(&server)
        .await;
    let client = client(&server, ApiVersion::default());
    let request = request().with_extra("future_parameter", json!({"level": 2}));
    let batch = MessageBatchCreateRequest::new()
        .add_request_item(BatchRequestItem::new("one", request.clone()));
    let _ = client.messages().create(request, None).await;
    let _ = client.message_batches().create(batch, None).await;
    let bodies: Vec<serde_json::Value> = server
        .received_requests()
        .await
        .unwrap()
        .iter()
        .map(|request| request.body_json().unwrap())
        .collect();
    assert_eq!(bodies[0]["future_parameter"], json!({"level": 2}));
    assert_eq!(
        bodies[1]["requests"][0]["params"]["future_parameter"],
        json!({"level": 2})
    );
}

/// How a request with nested extras goes out through each endpoint: its body,
/// or the error that kept it from being sent.
async fn send_everywhere(request: MessageRequest) -> [Result<Value, String>; 3] {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(400))
        .mount(&server)
        .await;
    let client = client(&server, ApiVersion::default());
    let batch = MessageBatchCreateRequest::new()
        .add_request_item(BatchRequestItem::new("one", request.clone()));
    let mut count = TokenCountRequest::new();
    count.messages.clone_from(&request.messages);
    count.output_config.clone_from(&request.output_config);
    count.thinking.clone_from(&request.thinking);
    let errors = [
        client.messages().create(request, None).await.unwrap_err(),
        client
            .message_batches()
            .create(batch, None)
            .await
            .unwrap_err(),
        client
            .messages()
            .count_tokens(count, None)
            .await
            .unwrap_err(),
    ];
    let sent = server.received_requests().await.unwrap();
    let mut bodies = sent
        .iter()
        .map(|request| request.body_json::<Value>().unwrap());
    errors.map(|error| match error {
        AnthropicError::Api { .. } => {
            let mut body = bodies.next().unwrap();
            if let Some(params) = body.pointer_mut("/requests/0/params") {
                body = params.take();
            }
            Ok(body)
        }
        error => Err(error.to_string()),
    })
}

#[tokio::test]
async fn nested_extras_cannot_replace_a_field() {
    let mut requests = Vec::new();
    for name in ["content", "clear_at"] {
        let mut colliding = request();
        colliding.messages[0].extra.insert(name.into(), json!([]));
        requests.push((name, colliding));
    }
    let mut thinking = request();
    let mut config = ThinkingConfig::adaptive();
    config.extra.insert("budget_tokens".into(), json!(1));
    thinking.thinking = Some(config);
    requests.push(("budget_tokens", thinking));
    let mut effort = request();
    let mut config = OutputConfig::new();
    config.extra.insert("effort".into(), json!("max"));
    effort.output_config = Some(config);
    requests.push(("effort", effort));
    for (name, request) in requests {
        for result in send_everywhere(request).await {
            let error = result.expect_err(name);
            assert!(error.contains(&format!("`{name}` has a field")), "{error}");
        }
    }
}

#[tokio::test]
async fn a_format_extra_cannot_replace_the_output_format() {
    let mut request = request().output_format(OutputFormat::json_schema(json!({"type": "object"})));
    let mut config = OutputConfig::new();
    config
        .extra
        .insert("format".into(), json!({"type": "text"}));
    request.output_config = Some(config);
    let server = MockServer::start().await;
    let client = client(&server, ApiVersion::default());
    let batch = MessageBatchCreateRequest::new()
        .add_request_item(BatchRequestItem::new("one", request.clone()));
    for error in [
        client.messages().create(request, None).await.unwrap_err(),
        client
            .message_batches()
            .create(batch, None)
            .await
            .unwrap_err(),
    ] {
        assert!(
            error.to_string().contains("`format` has a field"),
            "{error}"
        );
    }
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn new_nested_fields_go_out_as_they_are() {
    let mut request = request();
    let future = json!({"level": 2});
    request.messages[0]
        .extra
        .insert("future".into(), future.clone());
    let mut config = OutputConfig::new();
    config.extra.insert("future".into(), future.clone());
    request.output_config = Some(config);
    for result in send_everywhere(request).await {
        let body = result.unwrap();
        assert_eq!(body["messages"][0]["future"], future);
        assert_eq!(body["messages"][0]["content"][0]["type"], "text");
        assert_eq!(body["output_config"]["future"], future);
        let message: Message = serde_json::from_value(body["messages"][0].clone()).unwrap();
        assert_eq!(message.extra["future"], future);
    }
}
