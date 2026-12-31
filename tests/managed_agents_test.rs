//! How requests to Managed Agents are built, paged and streamed.
//!
//! `reference_test` covers the documented request and response of every method.

use futures::StreamExt;
use serde_json::{json, Value};
use threatflux_anthropic_sdk::{
    models::{common::ContentBlock, managed_agents::*, message::FieldUpdate},
    types::{Pagination, PaginationLimits, RequestOptions},
    Client, Config,
};
use wiremock::{
    matchers::{any, query_param},
    Mock, MockServer, Request, ResponseTemplate,
};

async fn server(response: Value) -> (MockServer, Client) {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(200).set_body_json(response))
        .mount(&server)
        .await;
    let client = client(&server);
    (server, client)
}

fn client(server: &MockServer) -> Client {
    let config = Config::new("sk-ant-test")
        .unwrap()
        .with_base_url(server.uri().parse().unwrap());
    Client::new(config)
}

async fn only_request(server: &MockServer) -> Request {
    let mut requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 1);
    requests.remove(0)
}

fn wire(value: impl serde::Serialize) -> Value {
    serde_json::to_value(value).unwrap()
}

#[test]
fn an_agent_request_has_the_documented_shape() {
    let schema: CustomToolInputSchema = serde_json::from_value(json!({
        "type": "object", "properties": {"order": {"type": "string"}}, "required": ["order"]
    }))
    .unwrap();
    let toolset = AgentTool::AgentToolset {
        configs: Some(vec![AgentToolConfig::new("bash").enabled(false)]),
        default_config: Some(
            AgentToolDefaults::new().permission_policy(PermissionPolicy::AlwaysAsk),
        ),
    };
    let request = AgentCreateRequest::new(
        "Support",
        AgentModel::new("claude-opus-5-5").effort(AgentEffort::High),
    )
    .system("Help with orders.")
    .mcp_servers(vec![McpServer::new("github", "https://mcp.example.com")])
    .tools(vec![
        toolset,
        AgentTool::Custom(CustomTool::new("get_order", "Look up an order", schema)),
    ])
    .with_extra("future_setting", 1);

    assert_eq!(
        wire(request),
        json!({
            "model": {"id": "claude-opus-5-5", "effort": {"type": "high"}},
            "name": "Support",
            "system": "Help with orders.",
            "mcp_servers": [{"type": "url", "name": "github", "url": "https://mcp.example.com"}],
            "tools": [
                {
                    "type": "agent_toolset_20260401",
                    "configs": [{"name": "bash", "enabled": false}],
                    "default_config": {"permission_policy": {"type": "always_ask"}}
                },
                {
                    "type": "custom",
                    "name": "get_order",
                    "description": "Look up an order",
                    "input_schema": {
                        "type": "object",
                        "properties": {"order": {"type": "string"}}, "required": ["order"]
                    }
                }
            ],
            "future_setting": 1
        })
    );
}

#[test]
fn a_session_request_has_the_documented_shape() {
    let request = SessionCreateRequest::new("agent_1", "env_1")
        .budget(BudgetLimit::new(MonetaryAmount::new("2500", "USD")))
        .initial_events(vec![SendEvent::user_text("Hello")])
        .vault_ids(vec!["vlt_1".to_owned()]);
    let sent = wire(request);
    assert_eq!(sent["agent"], json!({"type": "agent", "id": "agent_1"}));
    assert_eq!(sent["environment_id"], "env_1");
    assert_eq!(
        sent["budget"]["max_list_cost"],
        json!({"amount": "2500", "currency": "USD"})
    );
    assert_eq!(
        sent["initial_events"],
        json!([{"type": "user.message", "content": [{"type": "text", "text": "Hello"}]}])
    );
    assert!(sent.get("title").is_none());
}

#[test]
fn an_update_can_clear_a_field() {
    let mut request = SessionUpdateRequest::new().title("Refund");
    assert_eq!(wire(&request), json!({"title": "Refund"}));
    request.title = FieldUpdate::Null;
    assert_eq!(wire(&request), json!({"title": null}));
    request.title = FieldUpdate::Missing;
    assert_eq!(wire(&request), json!({}));
}

#[test]
fn a_secret_is_sent_but_not_logged() {
    let request = CredentialCreateRequest::new(CredentialAuthParams::StaticBearer {
        token: "hunter2".into(),
        mcp_server_url: "https://mcp.example.com".to_owned(),
    });
    assert!(!format!("{request:?}").contains("hunter2"));
    assert_eq!(wire(request)["auth"]["token"], "hunter2");
}

#[test]
fn unknown_kinds_and_values_survive() {
    let policy = json!({"type": "sometimes", "days": ["monday"]});
    let read: PermissionPolicy = serde_json::from_value(policy.clone()).unwrap();
    assert_eq!(read, PermissionPolicy::Unknown(policy.clone()));
    assert_eq!(wire(read), policy);

    let event = json!({"type": "agent.dream", "id": "sevt_1", "depth": 2});
    let read: SessionEvent = serde_json::from_value(event.clone()).unwrap();
    assert_eq!(read.id(), None);
    assert_eq!(wire(read), event);
}

/// The fixture holds one event of each published kind, with every field set.
#[test]
fn every_kind_of_session_event_is_read_completely() {
    let events = include_str!("fixtures/reference/session_events.json");
    let events: Vec<Value> = serde_json::from_str(events).unwrap();
    assert_eq!(events.len(), 44);
    for event in events {
        let read: SessionEvent = serde_json::from_value(event.clone()).unwrap();
        assert!(!format!("{read:?}").contains("Unknown("), "{event}");
        assert_eq!(read.id(), event.get("id").and_then(Value::as_str));
        assert_eq!(wire(read), event);

        // Every variant has an `extra` for fields that the SDK does not model.
        let mut newer = event;
        newer["future"] = json!({"kept": true});
        let read: SessionEvent = serde_json::from_value(newer.clone()).unwrap();
        assert!(!format!("{read:?}").contains("Unknown("), "{newer}");
        assert_eq!(wire(read), newer);
    }
}

#[tokio::test]
async fn memory_stores_get_their_own_beta_header_only() {
    let (server, client) = server(json!({"id": "mem_1", "type": "memory_deleted"})).await;
    let memories = client.memory_stores().memories("memstore_1");
    let condition = MemoryDeleteParams::new().expected_content_sha256("ab12");
    memories
        .delete("mem_1", Some(condition), None)
        .await
        .unwrap();
    let request = only_request(&server).await;
    assert_eq!(request.headers["anthropic-beta"], "agent-memory-2026-07-22");
    assert_eq!(request.url.query(), Some("expected_content_sha256=ab12"));
}

#[tokio::test]
async fn an_id_cannot_leave_its_path_segment() {
    let (server, client) = server(json!({"id": "vlt_1", "vault_id": "vlt_1"})).await;
    client.vaults().delete("a/../b?c", None).await.unwrap();
    let request = only_request(&server).await;
    assert_eq!(request.url.path(), "/v1/vaults/a%2F..%2Fb%3Fc");
    assert!(client.vaults().delete("..", None).await.is_err());
    assert!(client.vaults().delete("", None).await.is_err());
    only_request(&server).await;
}

#[tokio::test]
async fn list_filters_use_the_documented_query_names() {
    let (server, client) = server(json!({"data": [], "next_page": null})).await;
    let params = SessionListParams::new()
        .agent_id("agent_1")
        .created_at_gte("2026-12-01T00:00:00Z".parse::<jiff::Timestamp>().unwrap())
        .statuses(vec![SessionStatus::Idle, SessionStatus::Running])
        .limit(5_u32);
    client.sessions().list(Some(params), None).await.unwrap();
    let request = only_request(&server).await;
    let query: Vec<_> = request.url.query_pairs().into_owned().collect();
    let query: Vec<_> = query
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_str()))
        .collect();
    assert_eq!(
        query,
        [
            ("agent_id", "agent_1"),
            ("created_at[gte]", "2026-12-01T00:00:00Z"),
            ("limit", "5"),
            ("statuses[]", "idle"),
            ("statuses[]", "running"),
        ]
    );
}

#[tokio::test]
async fn pages_follows_the_token_and_keeps_the_filters() {
    let vault = |id: &str| {
        json!({
            "id": id, "type": "vault", "display_name": "Vault", "metadata": {},
            "archived_at": null, "created_at": "2026-10-03T00:00:00Z",
            "updated_at": "2026-10-03T00:00:00Z"
        })
    };
    let server = MockServer::start().await;
    Mock::given(query_param("page", "page_2"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({"data": [vault("vlt_2")], "next_page": null})),
        )
        .mount(&server)
        .await;
    Mock::given(any())
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({"data": [vault("vlt_1")], "next_page": "page_2"})),
        )
        .with_priority(9)
        .mount(&server)
        .await;

    let params = VaultListParams::try_from(Pagination::new().with_limit(1)).unwrap();
    let limits = PaginationLimits::default();
    let pages = client(&server)
        .vaults()
        .pages(params, limits, None)
        .unwrap();
    let ids: Vec<_> = pages
        .map(|page| page.unwrap()[0].id.clone())
        .collect()
        .await;
    assert_eq!(ids, ["vlt_1", "vlt_2"]);
    for request in server.received_requests().await.unwrap() {
        assert!(request.url.query().unwrap().contains("limit=1"));
    }
}

#[tokio::test]
async fn a_worker_names_itself_and_may_find_no_work() {
    let (server, client) = server(Value::Null).await;
    let work = client.environments().work("env_1");
    let params = EnvironmentWorkPollParams::new().block_ms(500);
    let item = work.poll(Some("worker-1"), Some(params), None).await;
    assert_eq!(item.unwrap(), None);
    let request = only_request(&server).await;
    assert_eq!(request.headers["anthropic-worker-id"], "worker-1");
    assert_eq!(request.url.query(), Some("block_ms=500"));
    assert!(request.body.is_empty());
}

#[tokio::test]
async fn event_helpers_send_the_documented_events() {
    let (server, client) = server(json!({"data": []})).await;
    let events = client.sessions().events("sesn_1");
    let rubric = OutcomeRubric::Text {
        content: "Cites a source".to_owned(),
    };
    events.send_user_message("Hi", None).await.unwrap();
    events.interrupt(None).await.unwrap();
    events.confirm_tool("sevt_1", false, None).await.unwrap();
    events
        .custom_tool_result("sevt_2", vec![ContentBlock::text("42")], None)
        .await
        .unwrap();
    events.define_outcome("Answer", rubric, None).await.unwrap();
    events.system_message("Be brief.", None).await.unwrap();

    let sent: Vec<Value> = server
        .received_requests()
        .await
        .unwrap()
        .iter()
        .map(|request| request.body_json::<Value>().unwrap()["events"][0].clone())
        .collect();
    let text = |text: &str| json!([{"type": "text", "text": text}]);
    assert_eq!(
        sent,
        [
            json!({"type": "user.message", "content": text("Hi")}),
            json!({"type": "user.interrupt"}),
            json!({"type": "user.tool_confirmation", "tool_use_id": "sevt_1", "result": "deny"}),
            json!({"type": "user.custom_tool_result", "custom_tool_use_id": "sevt_2", "content": text("42")}),
            json!({"type": "user.define_outcome", "description": "Answer",
                   "rubric": {"type": "text", "content": "Cites a source"}}),
            json!({"type": "system.message", "content": text("Be brief.")}),
        ]
    );
}

const IDLE: &str = r#"{"type":"session.status_idle","id":"sevt_2","processed_at":"2026-04-01T00:00:02Z","stop_reason":{"type":"requires_action","event_ids":["sevt_1"]}}"#;
const TEXT: &str = r#"{"type":"agent.message","id":"sevt_1","processed_at":"2026-04-01T00:00:00Z","content":[{"type":"text","text":"hi"}]}"#;

/// Serve `body` as an event stream and collect what the client reads.
async fn stream(body: String) -> (Vec<Result<SessionEvent, String>>, Request) {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(200).set_body_raw(body, "text/event-stream"))
        .mount(&server)
        .await;
    let events = client(&server).sessions().events("sesn_1");
    let deltas = [EventDeltaType::AgentMessage];
    let options = RequestOptions::new().with_managed_agents();
    let stream = events
        .stream_with_event_deltas(&deltas, Some(options))
        .await;
    let events = stream
        .unwrap()
        .map(|event| event.map_err(|error| error.to_string()))
        .collect()
        .await;
    (events, only_request(&server).await)
}

#[tokio::test]
async fn a_stream_delivers_known_and_unknown_events() {
    let future = r#"{"type":"agent.dream","id":"sevt_3"}"#;
    let body = format!(
        ": keep-alive\n\nevent: message\ndata: {TEXT}\n\nevent: ping\ndata: {{\"type\":\"ping\"}}\n\n\
         event: message\ndata: {IDLE}\n\nevent: message\ndata: {future}\n\ndata: [DONE]\n\n"
    );
    let (events, request) = stream(body).await;
    assert_eq!(events.len(), 3, "{events:?}");
    assert_eq!(events[0].as_ref().unwrap().id(), Some("sevt_1"));
    let Ok(SessionEvent::SessionStatusIdle { stop_reason, .. }) = &events[1] else {
        panic!("{events:?}");
    };
    let expected = SessionStopReason::RequiresAction {
        event_ids: vec!["sevt_1".to_owned()],
    };
    assert_eq!(stop_reason, &expected);
    assert!(matches!(events[2], Ok(SessionEvent::Unknown(_))));

    assert_eq!(
        request.headers["anthropic-beta"],
        "managed-agents-2026-04-01"
    );
    assert_eq!(
        request.url.query(),
        Some("event_deltas%5B%5D=agent.message")
    );
}

#[tokio::test]
async fn a_stream_ends_at_the_first_malformed_event() {
    let body = format!("data: {TEXT}\n\ndata: {{not json}}\n\ndata: {IDLE}\n\n");
    let (events, _) = stream(body).await;
    assert_eq!(events.len(), 2);
    assert!(events[0].is_ok());
    assert!(events[1].is_err());
}

/// Send the same initial events with each request that takes them.
async fn send_initial_events(
    client: &Client,
    events: &Value,
    through_extra: bool,
) -> [threatflux_anthropic_sdk::Result<()>; 3] {
    let typed = |events: &Value| -> Vec<SendEvent> {
        let events = events.as_array().unwrap();
        events.iter().cloned().map(SendEvent::Unknown).collect()
    };
    let hello = vec![SendEvent::user_text("Hello")];
    let mut session = SessionCreateRequest::new("agent_1", "env_1");
    let mut create = DeploymentCreateRequest::new("Weekly", "agent_1", "env_1", hello.clone());
    let mut update = DeploymentUpdateRequest::new();
    if through_extra {
        session = session.initial_events(hello.clone());
        session = session.with_extra("initial_events", events.clone());
        create = create.with_extra("initial_events", events.clone());
        update = update.with_extra("initial_events", events.clone());
    } else {
        session = session.initial_events(typed(events));
        create.initial_events = typed(events);
        update = update.initial_events(typed(events));
    }
    let deployments = client.deployments();
    [
        client.sessions().create(session, None).await.map(drop),
        deployments.create(create, None).await.map(drop),
        deployments.update("depl_1", update, None).await.map(drop),
    ]
}

#[tokio::test]
async fn malformed_initial_events_are_never_sent() {
    let (server, client) = server(json!({})).await;
    let malformed = [
        json!([{"type": "user.message"}]),
        json!([{"content": []}]),
        json!([null]),
        json!([{"type": "user.message", "content": [
            {"type": "tool_result", "tool_use_id": "toolu_1", "content": "no"}
        ]}]),
    ];
    for events in &malformed {
        for through_extra in [false, true] {
            for result in send_initial_events(&client, events, through_extra).await {
                assert!(result.is_err(), "{events} {through_extra}");
            }
        }
    }
    for not_a_list in [json!("Hello"), json!(null)] {
        for result in send_initial_events(&client, &not_a_list, true).await {
            let error = result.unwrap_err().to_string();
            assert!(error.contains("must be an array"), "{error}");
        }
    }
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn valid_and_future_initial_events_go_out_as_they_are() {
    let events = json!([
        {"type": "user.message", "content": [{"type": "text", "text": "Hi"}], "future": 1},
        {"type": "future.event", "payload": {"kept": true}}
    ]);
    for through_extra in [false, true] {
        let (server, client) = server(json!({})).await;
        let _ = send_initial_events(&client, &events, through_extra).await;
        let requests = server.received_requests().await.unwrap();
        assert_eq!(requests.len(), 3);
        for request in requests {
            let body: Value = request.body_json().unwrap();
            assert_eq!(body["initial_events"], events);
        }
    }
}

#[tokio::test]
async fn an_update_without_initial_events_leaves_them_out() {
    let (server, client) = server(json!({})).await;
    let update = DeploymentUpdateRequest::new().name("Daily");
    let _ = client.deployments().update("depl_1", update, None).await;
    let body: Value = only_request(&server).await.body_json().unwrap();
    assert_eq!(body, json!({"name": "Daily"}));
}

#[tokio::test]
async fn a_walk_refuses_a_page_among_the_extras() {
    let (server, client) = server(json!({"data": [], "next_page": "p2"})).await;
    let params = SessionListParams::new().with_extra("page", "p1");
    let walk = client
        .sessions()
        .pages(params, PaginationLimits::default(), None);
    let error = walk.err().expect("refused before the first request");
    assert!(error.to_string().contains("`page` has a field"), "{error}");
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn a_walk_keeps_other_extras_on_every_page() {
    let server = MockServer::start().await;
    for (page, next) in [("p1", json!("p2")), ("p2", json!(null))] {
        Mock::given(query_param("page", page))
            .and(query_param("future_filter", "on"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({"data": [], "next_page": next})),
            )
            .expect(1)
            .mount(&server)
            .await;
    }
    let params = SessionListParams::new()
        .page("p1")
        .with_extra("future_filter", "on");
    let pages: Vec<_> = client(&server)
        .sessions()
        .pages(params, PaginationLimits::default(), None)
        .unwrap()
        .collect()
        .await;
    assert_eq!(pages.len(), 2);
    assert!(pages.iter().all(Result::is_ok), "{pages:?}");
    server.verify().await;
}
