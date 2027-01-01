//! The organization, its users, invites, API keys and workspaces.

use crate::support::*;
use serde_json::{json, Value};
use threatflux_anthropic_sdk::models::admin::*;
use wiremock::{matchers::any, Mock, ResponseTemplate};

fn user(role: &str) -> Value {
    json!({"id": "user_1", "type": "user", "email": "a@example.com", "name": "A",
        "role": role, "added_at": "2026-12-01T00:00:00Z"})
}

fn workspace() -> Value {
    json!({"id": "wrkspc_1", "type": "workspace", "name": "W", "archived_at": null,
        "created_at": "2026-12-01T00:00:00Z", "display_color": "#6C5BB9", "tags": {}})
}

#[tokio::test]
async fn one_unusual_role_does_not_fail_a_list_of_users() {
    let roles = ["owner", "primary_owner", "membership_admin", "future_role"];
    let mut body = empty_page();
    body["data"] = roles.map(user).to_vec().into();
    let (client, _server) = json_server(body).await;
    let api = client.admin().unwrap().organization();

    let users = api.list_users(None, None).await.unwrap().data;
    let read: Vec<_> = users.iter().map(|user| user.role.clone()).collect();
    let future = UserRole::Unknown("future_role".to_owned());
    let expected = [
        UserRole::Owner,
        UserRole::PrimaryOwner,
        UserRole::MembershipAdmin,
        future,
    ];
    assert_eq!(read, expected);
    assert_eq!(serde_json::to_value(&users[3]).unwrap()["role"], roles[3]);

    // The older member type must not make an owner look like a plain member.
    #[allow(deprecated)]
    let members = api.list_members(None, None).await.unwrap().data;
    let read: Vec<_> = members.iter().map(|member| member.role.as_str()).collect();
    assert_eq!(read, ["owner", "owner", "membership_admin", "future_role"]);
}

#[test]
fn a_restricted_developer_can_be_read_and_assigned() {
    let member: WorkspaceMember = serde_json::from_value(json!({
        "type": "workspace_member", "user_id": "user_1", "workspace_id": "wrkspc_1",
        "workspace_role": "workspace_restricted_developer"
    }))
    .unwrap();
    let role = WorkspaceMemberRole::WorkspaceRestrictedDeveloper;
    assert_eq!(member.workspace_role, role);

    let role = WorkspaceMemberCreateRole::WorkspaceRestrictedDeveloper;
    let request = serde_json::to_value(WorkspaceMemberCreateRequest::new("user_1", role)).unwrap();
    assert_eq!(request["workspace_role"], "workspace_restricted_developer");
}

#[tokio::test]
async fn user_and_invite_filters_reach_the_query() {
    let (client, server) = json_server(empty_page()).await;
    let api = client.admin().unwrap().organization();
    let params = UserListParams::new()
        .with_email("a+b@example.com")
        .with_roles([UserRole::Admin, UserRole::Billing]);
    api.list_users_with_params(params, None).await.unwrap();
    let request = only_request(&server).await;
    let expected = [
        ("email", "a+b@example.com"),
        ("roles[]", "admin"),
        ("roles[]", "billing"),
    ];
    assert_eq!(query(&request), pairs(&expected));

    server.reset().await;
    let ok = ResponseTemplate::new(200).set_body_json(empty_page());
    Mock::given(any()).respond_with(ok).mount(&server).await;
    let params = InviteListParams::new()
        .with_email("a+b@example.com")
        .with_roles([UserRole::Managed])
        .with_statuses([InviteStatus::Pending]);
    api.list_invites_with_params(params, None).await.unwrap();
    let request = only_request(&server).await;
    let expected = [
        ("email", "a+b@example.com"),
        ("roles[]", "managed"),
        ("statuses[]", "pending"),
    ];
    assert_eq!(query(&request), pairs(&expected));
}

#[tokio::test]
async fn workspace_and_key_filters_reach_the_query() {
    let (client, server) = json_server(empty_page()).await;
    let params = WorkspaceListParams::new()
        .include_default(true)
        .with_ids(["wrkspc_1", "wrkspc_2"])
        .with_user_profile_ids(["uprof_1"]);
    let api = client.admin().unwrap().workspaces();
    api.list_with_params(params, None).await.unwrap();
    let expected = [
        ("ids[]", "wrkspc_1"),
        ("ids[]", "wrkspc_2"),
        ("include_default", "true"),
        ("user_profile_ids[]", "uprof_1"),
    ];
    assert_eq!(query(&only_request(&server).await), pairs(&expected));

    let (client, server) = json_server(empty_page()).await;
    let params = ApiKeyListParams::new()
        .with_key_types([ApiKeyType::LegacyAdmin])
        .with_principal_ids(["user_1", ""]);
    let api = client.admin().unwrap().api_keys();
    api.list_with_params(params, None).await.unwrap();
    let expected = [
        ("key_types[]", "legacy_admin"),
        ("principal_ids[]", ""),
        ("principal_ids[]", "user_1"),
    ];
    assert_eq!(query(&only_request(&server).await), pairs(&expected));
}

#[tokio::test]
async fn a_list_that_promises_more_without_a_cursor_ends_in_an_error() {
    let mut body = empty_page();
    body["has_more"] = true.into();
    let (client, server) = json_server(body).await;
    let admin = client.admin().unwrap();
    assert!(admin.workspaces().list_all(None).await.is_err());
    only_request(&server).await;
}

#[tokio::test]
async fn ids_cannot_leave_their_path_segment() {
    let (client, server) = json_server(workspace()).await;
    let api = client.admin().unwrap().workspaces();
    api.get("a/b?c", None).await.unwrap();
    let request = only_request(&server).await;
    assert_eq!(request.url.path(), "/v1/organizations/workspaces/a%2Fb%3Fc");
    assert_eq!(request.url.query(), None);
    assert!(api.archive("", None).await.is_err());
}

#[test]
fn requests_leave_out_what_is_not_set() {
    let create = serde_json::to_value(WorkspaceCreateRequest::new("W")).unwrap();
    assert_eq!(create, json!({"name": "W"}));
    let update = serde_json::to_value(WorkspaceUpdateRequest::new()).unwrap();
    assert_eq!(update, json!({}));
    let update = ApiKeyUpdateRequest::new().status("inactive");
    let update = serde_json::to_value(update).unwrap();
    assert_eq!(update, json!({"status": "inactive"}));
}

#[test]
fn data_residency_has_the_documented_fields() {
    let limited = WorkspaceDataResidency::new()
        .allow_only([InferenceGeo::Us])
        .default_inference_geo(InferenceGeo::Us)
        .workspace_geo(WorkspaceGeo::Us);
    let json = json!({"allowed_inference_geos": ["us"], "default_inference_geo": "us",
        "workspace_geo": "us"});
    assert_eq!(serde_json::to_value(&limited).unwrap(), json);
    let read: WorkspaceDataResidency = serde_json::from_value(json).unwrap();
    assert_eq!(read, limited);

    let open = WorkspaceDataResidency::new().unrestricted();
    let json = json!({"allowed_inference_geos": "unrestricted"});
    assert_eq!(serde_json::to_value(&open).unwrap(), json);

    // The older setter now sends the field that the API reads.
    #[allow(deprecated)]
    let older = WorkspaceCreateRequest::new("W").data_residency_inference_geographies(["us"]);
    let json = serde_json::to_value(older).unwrap();
    let expected = json!({"allowed_inference_geos": ["us"]});
    assert_eq!(json["data_residency"], expected);
}

#[tokio::test]
async fn inference_data_privacy_brings_its_beta_header() {
    let privacy = InferenceDataPrivacy::new()
        .human_review(HumanReviewMode::Disabled)
        .safeguards_storage(RetainedDataStorage::Internal)
        .transcripts_storage(RetainedDataStorage::External {
            external_storage_id: "estrg_1".to_owned(),
        });
    let (client, server) = json_server(workspace()).await;
    let request = WorkspaceCreateRequest::new("W").inference_data_privacy(privacy);
    let api = client.admin().unwrap().workspaces();
    api.create(request, None).await.unwrap();
    let request = only_request(&server).await;
    assert_eq!(beta(&request), Some("efs-2026-10-01"));
    let body: Value = serde_json::from_slice(&request.body).unwrap();
    let expected = json!({
        "human_review": {"type": "disabled"},
        "safeguards_storage": {"type": "internal"},
        "transcripts_storage": {"type": "external", "external_storage_id": "estrg_1"}
    });
    assert_eq!(body["inference_data_privacy"], expected);
}

#[test]
fn an_api_key_names_its_workspace_under_both_versions() {
    let key = |fields: Value| -> ApiKey {
        let mut key = json!({"id": "apikey_1", "type": "api_key", "name": "K"});
        let all = key.as_object_mut().unwrap();
        all.extend(fields.as_object().unwrap().clone());
        serde_json::from_value(key).unwrap()
    };
    let older = key(json!({"workspace_id": "wrkspc_1"}));
    assert_eq!(older.workspace(), Some("wrkspc_1"));
    let scope = json!({"type": "workspace", "workspace_id": "wrkspc_2"});
    let default = key(json!({"workspace_id": null, "scope": scope}));
    assert_eq!(default.workspace(), Some("wrkspc_2"));

    let admin = key(json!({"scope": {"type": "organization"}, "principal": null,
        "key_type": "legacy_admin"}));
    assert_eq!(admin.workspace(), None);
    assert_eq!(admin.scope, Some(ApiKeyScope::Organization));
    assert_eq!(admin.key_type, Some(ApiKeyType::LegacyAdmin));

    let future = key(json!({"scope": {"type": "region", "id": 1}}));
    assert!(matches!(future.scope, Some(ApiKeyScope::Unknown(_))));
}

#[test]
fn inference_locations_refuse_a_list_with_a_wrong_entry() {
    let read = |json: &Value| serde_json::from_value::<AllowedInferenceGeos>(json.clone());
    let error = read(&json!(["us", 1])).unwrap_err().to_string();
    assert!(error.contains("invalid type: integer `1`"), "{error}");
    let kept = [
        json!("unrestricted"),
        json!(["us", "mars"]),
        json!({"except": ["us"]}),
    ];
    for json in &kept {
        assert_eq!(&serde_json::to_value(read(json).unwrap()).unwrap(), json);
    }
    assert!(matches!(
        read(&kept[2]),
        Ok(AllowedInferenceGeos::Unknown(_))
    ));
}
