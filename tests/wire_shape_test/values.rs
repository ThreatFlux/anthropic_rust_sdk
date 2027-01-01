//! Values that must survive: nulls that clear a field, unknown variants, IDs
//! with reserved characters, and secrets that must not be printed.

use serde_json::{json, Value};
use threatflux_anthropic_sdk::{
    models::{
        common::ResumptionState,
        managed_agents::EnvironmentWork,
        message::FieldUpdate,
        organization::{
            ClaudeCodeDefaultSettingsUpdateRequest, ClaudeTagBundleCredentialAuthParams,
            ClaudeTagBundleCredentialAuthUpdate, ClaudeTagSettingsUpdate,
            ExternalStorageUpdateRequest, SpendLimitListParams, SpendLimitSetRequest,
            WorkspaceRateLimitUpdateValue,
        },
        webhook::WebhookEvent,
    },
    Client, Config,
};
use wiremock::{matchers::any, Mock, MockServer, ResponseTemplate};

#[test]
fn null_clears_a_field_and_lifts_a_limit() {
    let mut update = ClaudeTagSettingsUpdate::new();
    update.model = FieldUpdate::Null;
    assert_eq!(
        serde_json::to_value(update).unwrap(),
        json!({"model": null})
    );

    let body = json!({"amount": null, "scope": {"type": "user", "user_id": "user_1"}});
    let request: SpendLimitSetRequest = serde_json::from_value(body.clone()).unwrap();
    assert_eq!(serde_json::to_value(request).unwrap(), body);
}

/// The field has to be in the JSON of the request. Its value can be null.
fn keeps_null_apart_from_missing<T>(field: &str, body: Value)
where
    T: serde::de::DeserializeOwned + serde::Serialize + std::fmt::Debug,
{
    let mut null = body.clone();
    null[field] = Value::Null;
    for body in [&body, &null] {
        let request: T = serde_json::from_value(body.clone()).unwrap();
        assert_eq!(&serde_json::to_value(request).unwrap(), body);
    }

    let mut missing = body;
    missing.as_object_mut().unwrap().remove(field);
    let error = serde_json::from_value::<T>(missing).unwrap_err();
    assert_eq!(error.to_string(), format!("missing field `{field}`"));
}

#[test]
fn a_required_field_that_can_be_null_is_never_filled_in() {
    keeps_null_apart_from_missing::<SpendLimitSetRequest>(
        "amount",
        json!({"amount": "500", "scope": {"type": "organization"}}),
    );
    keeps_null_apart_from_missing::<WorkspaceRateLimitUpdateValue>(
        "value",
        json!({"type": "requests_per_minute", "value": 50}),
    );
    keeps_null_apart_from_missing::<ExternalStorageUpdateRequest>(
        "display_name",
        json!({"display_name": "Archive"}),
    );
    keeps_null_apart_from_missing::<ClaudeCodeDefaultSettingsUpdateRequest>(
        "settings",
        json!({"settings": {"model": "opus"}}),
    );
}

#[test]
fn an_unknown_resumption_state_keeps_its_data() {
    let sent = json!({"type": "available_later", "token": "opaque"});
    let state: ResumptionState = serde_json::from_value(sent.clone()).unwrap();
    assert_eq!(state, ResumptionState::Unknown(sent.clone()));
    assert_eq!(serde_json::to_value(state).unwrap(), sent);
}

#[test]
fn an_event_about_the_organization_has_no_workspace() {
    let body = json!({
        "id": "whevt_1",
        "type": "event",
        "created_at": "2026-12-01T00:00:00Z",
        "data": {"id": "extkey_1", "organization_id": "org_1", "type": "external_key.failed"}
    });
    let event = WebhookEvent::parse(&body.to_string()).unwrap();
    assert_eq!(event.data.workspace_id, None);
    assert_eq!(event.data.event_type, "external_key.failed");
}

#[test]
fn spend_limits_can_be_listed_for_one_workspace() {
    let params = SpendLimitListParams::new().workspace_id("wrkspc_1");
    let params = serde_json::to_value(params).unwrap();
    assert_eq!(params, json!({"workspace_id": "wrkspc_1"}));
}

#[test]
fn keys_and_worker_secrets_are_not_printed() {
    let config = Config::new("sk-ant-private").unwrap();
    let printed = format!("{config:?}");
    assert!(!printed.contains("sk-ant-private"), "{printed}");
    assert!(printed.contains("max_retries"));

    let work: EnvironmentWork = serde_json::from_value(json!({
        "id": "work_1",
        "type": "work",
        "created_at": "2026-12-01T00:00:00Z",
        "data": {"id": "sesn_1", "type": "session"},
        "environment_id": "env_1",
        "metadata": {},
        "state": "queued",
        "secret": "private-value"
    }))
    .unwrap();
    assert!(!format!("{work:?}").contains("private-value"));
    let secret = work.secret.as_ref().map(|secret| secret.expose_secret());
    assert_eq!(secret, Some("private-value"));

    for key in [
        json!({"type": "gcp_service_account_key", "key": "private-value", "scope": "s"}),
        json!({"type": "basic", "username": "private-value", "password": "private-value"}),
    ] {
        let auth: ClaudeTagBundleCredentialAuthParams =
            serde_json::from_value(key.clone()).unwrap();
        let update: ClaudeTagBundleCredentialAuthUpdate =
            serde_json::from_value(key.clone()).unwrap();
        assert!(!format!("{auth:?} {update:?}").contains("private-value"));
        assert_eq!(serde_json::to_value(auth).unwrap(), key);
        assert_eq!(serde_json::to_value(update).unwrap(), key);
    }
}

#[test]
fn a_delegated_user_is_kept_when_left_out_and_removed_by_null() {
    let sent = |subject: FieldUpdate<String>| {
        let mut auth: ClaudeTagBundleCredentialAuthUpdate =
            serde_json::from_value(json!({"type": "gcp_service_account_key"})).unwrap();
        if let ClaudeTagBundleCredentialAuthUpdate::GcpServiceAccountKey { subject: s, .. } =
            &mut auth
        {
            *s = subject;
        }
        serde_json::to_value(auth).unwrap()
    };
    let kind = "gcp_service_account_key";
    assert_eq!(sent(FieldUpdate::Missing), json!({"type": kind}));
    assert_eq!(
        sent(FieldUpdate::Null),
        json!({"type": kind, "subject": null})
    );
    assert_eq!(
        sent(FieldUpdate::Value("ada@example.com".into())),
        json!({"type": kind, "subject": "ada@example.com"})
    );
}

#[tokio::test]
async fn an_id_cannot_address_another_endpoint() {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(404).set_body_json(Value::Null))
        .mount(&server)
        .await;
    let config = Config::new("sk-ant-test")
        .unwrap()
        .with_base_url(server.uri().parse().unwrap());
    let client = Client::new(config);
    let _ = client
        .message_batches()
        .retrieve("../../files/x", None)
        .await;
    let _ = client.files().get("a?b", None).await;
    let _ = client.models().get("a/b", None).await;
    let paths: Vec<_> = server
        .received_requests()
        .await
        .unwrap()
        .iter()
        .map(|request| request.url.path().to_owned())
        .collect();
    for path in &paths {
        let known = [
            "/v1/messages/batches/",
            "/v1/files/a%3Fb",
            "/v1/models/a%2Fb",
        ];
        assert!(
            known.iter().any(|prefix| path.starts_with(prefix)),
            "{path}"
        );
    }
    assert!(paths.len() >= 2);
}
