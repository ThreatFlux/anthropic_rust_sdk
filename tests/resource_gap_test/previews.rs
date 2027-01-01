//! Filters, paging and unknown values of the research-preview endpoints.

use super::*;
use threatflux_anthropic_sdk::models::{
    dream::{Dream, DreamCreateRequest, DreamInput, DreamOutputBehavior, DreamStatus},
    DreamListParams, SessionResourceParams, TunnelToken,
};

fn dream(status: &str) -> Value {
    json!({"id":"drm_1","type":"dream","created_at":"2026-12-01T00:00:00Z","inputs":[{"type":"memory_store","memory_store_id":"memstore_1"}],"model":{"id":"claude-opus-5-6"},"outputs":[],"status":status,"usage":{}})
}

async fn mount_pages(server: &MockServer, endpoint: &str, item: Value) {
    Mock::given(path(endpoint))
        .and(query_param("page", "page_2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data":[item]})))
        .with_priority(1)
        .mount(server)
        .await;
    Mock::given(path(endpoint))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"data":[item],"next_page":"page_2"})),
        )
        .mount(server)
        .await;
}

async fn queries(server: &MockServer) -> Vec<Vec<(String, String)>> {
    let requests = server.received_requests().await.unwrap();
    requests
        .iter()
        .map(|request| request.url.query_pairs().into_owned().collect())
        .collect()
}

fn pairs(query: &[(&str, &str)]) -> Vec<(String, String)> {
    query
        .iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect()
}

#[tokio::test]
async fn dream_filters_use_the_documented_names_on_every_page() {
    let server = MockServer::start().await;
    mount_pages(&server, "/v1/dreams", dream("running")).await;
    let params = DreamListParams::new()
        .created_after("2026-11-01T00:00:00Z")
        .status(DreamStatus::Running)
        .status("paused".into());
    let dreams = client(&server)
        .dreams()
        .pages(params, PaginationLimits::default(), None)
        .unwrap()
        .collect_items()
        .await
        .unwrap();
    assert_eq!(dreams.len(), 2);

    let filters = [
        ("created_at[gt]", "2026-11-01T00:00:00Z"),
        ("statuses[]", "running"),
        ("statuses[]", "paused"),
    ];
    let first = [&[("limit", "20")][..], &filters].concat();
    let second = [&[("limit", "20"), ("page", "page_2")][..], &filters].concat();
    assert_eq!(queries(&server).await, [pairs(&first), pairs(&second)]);
}

#[test]
fn dreams_keep_values_from_a_newer_api() {
    let mut json = dream("paused");
    json["inputs"][0] = json!({"type":"files","file_ids":["file_1"]});
    json["output_behavior"] = json!({"type":"append","memory_store_id":"memstore_2"});
    let dream: Dream = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(dream.status, DreamStatus::Unknown("paused".into()));
    assert!(matches!(dream.inputs[0], DreamInput::Unknown(_)));
    let written = serde_json::to_value(dream).unwrap();
    for field in ["status", "inputs", "output_behavior"] {
        assert_eq!(written[field], json[field]);
    }
}

#[test]
fn a_dream_request_refuses_malformed_inputs_and_keeps_future_ones() {
    let read = |field: &str, value: serde_json::Value| {
        let mut request = json!({"model":"claude-opus-5-6","inputs":[]});
        request[field] = value;
        serde_json::from_value::<DreamCreateRequest>(request)
    };
    let malformed = [
        (
            "inputs",
            json!([{"type":"sessions","session_ids":42}]),
            "invalid type: integer `42`",
        ),
        (
            "inputs",
            json!([{"type":"memory_store"}]),
            "missing field `memory_store_id`",
        ),
        (
            "inputs",
            json!([{"session_ids":["session_1"]}]),
            "missing field `type`",
        ),
        (
            "output_behavior",
            json!({"type":"update_existing"}),
            "missing field `memory_store_id`",
        ),
    ];
    for (field, value, expected) in malformed {
        let error = read(field, value).unwrap_err().to_string();
        assert!(error.contains(expected), "{error}");
    }

    let future = json!([{"type":"files","file_ids":["file_1"],"depth":null}]);
    let request = read("inputs", future.clone()).unwrap();
    assert!(matches!(request.inputs[0], DreamInput::Unknown(_)));
    assert_eq!(serde_json::to_value(request).unwrap()["inputs"], future);
}

/// The promise of `docs/api-coverage.md`: fields from a newer API are kept where
/// there is an `extra`, and only there. The session event tests cover variants
/// with an `extra` of their own.
#[test]
fn unknown_fields_survive_where_there_is_an_extra() {
    let inputs = json!([{"type":"sessions","session_ids":[],"future":true}]);
    let request = json!({"model":"claude-opus-5-6","inputs":inputs,"future":true});
    let request: DreamCreateRequest = serde_json::from_value(request).unwrap();
    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({"model":"claude-opus-5-6","inputs":[{"type":"sessions","session_ids":[]}],"future":true})
    );

    let store = json!({"type":"memory_store","memory_store_id":"memstore_1","future":true});
    let resource: SessionResourceParams = serde_json::from_value(store.clone()).unwrap();
    assert!(matches!(resource, SessionResourceParams::MemoryStore(_)));
    assert_eq!(serde_json::to_value(resource).unwrap(), store);
}

#[test]
fn a_dream_can_update_the_store_it_reads() {
    let request = DreamCreateRequest::new(Vec::new(), "claude-opus-5-6").output_behavior(
        DreamOutputBehavior::UpdateExisting {
            memory_store_id: "memstore_1".into(),
        },
    );
    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({"inputs":[],"model":"claude-opus-5-6","output_behavior":{"type":"update_existing","memory_store_id":"memstore_1"}})
    );
}

#[tokio::test]
async fn certificate_pages_keep_the_archived_filter() {
    let server = MockServer::start().await;
    let certificate = json!({"id":"tcrt_1","type":"tunnel_certificate","created_at":"2026-12-01T00:00:00Z","fingerprint":"ab","tunnel_id":"tnl_1"});
    mount_pages(&server, "/v1/tunnels/tnl_1/certificates", certificate).await;
    let certificates = client(&server)
        .tunnels()
        .certificates("tnl_1")
        .pages(
            Pagination::new().with_limit(1),
            Some(true),
            PaginationLimits::default(),
            None,
        )
        .unwrap()
        .collect_items()
        .await
        .unwrap();
    assert_eq!(certificates.len(), 2);
    assert_eq!(
        queries(&server).await,
        [
            pairs(&[("limit", "1"), ("include_archived", "true")]),
            pairs(&[
                ("limit", "1"),
                ("page", "page_2"),
                ("include_archived", "true")
            ]),
        ]
    );
}

#[test]
fn a_tunnel_token_stays_out_of_debug_output() {
    let json = json!({"id":"tok_1","type":"tunnel_token","tunnel_token":"hunter2"});
    let token: TunnelToken = serde_json::from_value(json).unwrap();
    assert_eq!(token.tunnel_token.expose_secret(), "hunter2");
    assert!(!format!("{token:?}").contains("hunter2"));
}
