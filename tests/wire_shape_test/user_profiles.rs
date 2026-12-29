//! User profiles, eligibility lists and Google data controls.

use crate::support::*;
use serde_json::{json, Value};
use std::collections::HashMap;
use threatflux_anthropic_sdk::{models::user_profile::*, PaginationLimits};
use wiremock::ResponseTemplate;

fn profile(fields: Value) -> UserProfile {
    let mut profile = json!({"id": "uprof_1", "type": "user_profile", "metadata": {},
        "created_at": "2026-12-01T00:00:00Z", "updated_at": "2026-12-01T00:00:00Z"});
    let all = profile.as_object_mut().unwrap();
    all.extend(fields.as_object().unwrap().clone());
    serde_json::from_value(profile).unwrap()
}

#[test]
fn enforcement_and_attestations_are_read() {
    let action = |kind: &str| {
        json!({"type": kind, "id": "enac_1", "action": "verify", "expires_at": null,
            "opened_at": "2026-12-01T00:00:00Z", "reason": "high_harm"})
    };
    let profile = profile(json!({
        "enforcement_status": "restricted",
        "enforcement_actions": [action("restriction"), action("ban"), action("pause")],
        "policy_attestations": {
            "efs_a": {"type": "list", "eligibility_list_id": "elst_1"},
            "efs_b": {"type": "policy"},
            "efs_c": {"type": "unspecified"}
        }
    }));
    let status = UserProfileEnforcementStatus::Restricted;
    assert_eq!(profile.enforcement_status, Some(status));
    let actions = profile.enforcement_actions.unwrap();
    let EnforcementAction::Restriction(details) = &actions[0] else {
        panic!("{actions:?}");
    };
    assert_eq!(details.reason, EnforcementReason::HighHarm);
    assert!(matches!(actions[1], EnforcementAction::Ban(_)));
    assert!(matches!(actions[2], EnforcementAction::Unknown(_)));
    let attestations = profile.policy_attestations.unwrap();
    let on_list = PolicyAttestation::List {
        eligibility_list_id: "elst_1".to_owned(),
    };
    assert_eq!(attestations["efs_a"], on_list);
    assert_eq!(attestations["efs_b"], PolicyAttestation::Policy);
}

#[test]
fn a_profile_from_an_older_version_is_still_read() {
    let profile = profile(
        json!({"external_id": "user_12345", "relationship": "external",
        "trust_grants": {}}),
    );
    assert_eq!(profile.enforcement_status, None);
    assert_eq!(profile.extra["external_id"], "user_12345");
}

#[tokio::test]
async fn user_profile_calls_send_a_beta_header_only_for_attestations() {
    let reply = json!({"id": "uprof_1", "type": "user_profile",
        "created_at": "2026-12-01T00:00:00Z", "updated_at": "2026-12-01T00:00:00Z"});
    let (client, server) = json_server(reply).await;
    let api = client.user_profiles();
    let details = ExternalUserDetails::new().reference_id("user_12345");
    let create = UserProfileCreateRequest::new().external_user_details(details);
    api.create(create, None).await.unwrap();
    let attestations = HashMap::from([("efs_a".to_owned(), None)]);
    let update = UserProfileUpdateRequest::new().policy_attestations(attestations);
    api.update("uprof_1", update, None).await.unwrap();

    let requests = server.received_requests().await.unwrap();
    assert_eq!(beta(&requests[0]), None);
    let attestation = Some("platform-efs-attestation-2026-11-05");
    assert_eq!(beta(&requests[1]), attestation);
    let body: Value = serde_json::from_slice(&requests[1].body).unwrap();
    assert_eq!(body, json!({"policy_attestations": {"efs_a": null}}));
}

#[tokio::test]
async fn user_profile_pages_keep_their_filters() {
    let (client, server) = json_server(empty_page()).await;
    let params = UserProfileListParams::new()
        .enforcement_status(vec![
            UserProfileEnforcementStatus::Banned,
            UserProfileEnforcementStatus::Pending,
        ])
        .page("page_2");
    let limits = PaginationLimits::default();
    let mut pages = client.user_profiles().pages(params, limits, None).unwrap();
    let first = futures::StreamExt::next(&mut pages).await;
    assert!(first.unwrap().unwrap().is_empty());
    assert!(futures::StreamExt::next(&mut pages).await.is_none());
    let expected = [
        ("enforcement_status[]", "banned"),
        ("enforcement_status[]", "pending"),
        ("page", "page_2"),
    ];
    assert_eq!(query(&only_request(&server).await), pairs(&expected));
}

#[tokio::test]
async fn an_eligibility_list_downloads_as_bytes() {
    let file = vec![0_u8, 159, 146, 150];
    let reply = ResponseTemplate::new(200).set_body_bytes(file.clone());
    let (client, sent) = server(reply).await;
    let lists = client.user_profiles().eligibility_lists();
    assert_eq!(lists.download("elst_1", None).await.unwrap(), file);
    let request = only_request(&sent).await;
    let path = "/v1/user_profiles/eligibility_lists/elst_1/content";
    assert_eq!(request.url.path(), path);
    assert_eq!(beta(&request), Some("platform-efs-attestation-2026-11-05"));

    let (client, _server) = server(ResponseTemplate::new(410)).await;
    let lists = client.user_profiles().eligibility_lists();
    assert!(lists.download("elst_1", None).await.is_err());
}

#[test]
fn an_action_url_stays_out_of_debug_output() {
    let url: ActionUrl = serde_json::from_value(json!({"type": "user_profile_action_url",
        "expires_at": "2026-12-01T00:00:00Z", "url": "https://example.com/secret"}))
    .unwrap();
    assert!(!format!("{url:?}").contains("example.com"));
    assert_eq!(url.url.expose_secret(), "https://example.com/secret");
}

#[test]
fn google_data_controls_that_are_on_are_read() {
    let bucket = json!({"bucket_name": "b", "project_number": "1"});
    let controls: GoogleDataControls = serde_json::from_value(json!({
        "type": "google_managed_data_controls", "bucket_label_value": "label",
        "updated_at": "2026-12-01T00:00:00Z", "user_profile_id": "uprof_1",
        "cmek": {
            "type": "enabled", "external_key_ids": {"us": "ekey_2"}, "retired_keys": [],
            "status": {
                "us": {"type": "pending", "effective_external_key_id": "ekey_1", "error": null},
                "eu": {"type": "not_configured", "effective_external_key_id": null}
            }
        },
        "storage": {
            "type": "enabled",
            "buckets": {"us": {"bucket_name": "b", "project_number": "1", "project_id": null,
                "location": null, "kms_key_name": null}},
            "retired_buckets": [],
            "status": {"us": {"type": "active", "validated_at": "2026-12-01T00:00:00Z",
                "effective_bucket": bucket, "failed_checks": [
                    {"check": "grant_mismatch", "message": "m", "role": "ingest"}]}}
        }
    }))
    .unwrap();
    let CmekControl::Enabled { status, .. } = &controls.cmek else {
        panic!("{controls:?}");
    };
    assert_eq!(status["us"].state, DataControlState::Pending);
    let effective = status["us"].effective_external_key_id.as_deref();
    assert_eq!(effective, Some("ekey_1"));
    let StorageControl::Enabled { status, .. } = &controls.storage else {
        panic!("{controls:?}");
    };
    let failed = status["us"].failed_checks.as_ref().unwrap();
    assert_eq!(failed[0].check, "grant_mismatch");

    let keys = HashMap::from([("eu".to_owned(), None)]);
    let update = GoogleDataControlsUpdateRequest::new().cmek(CmekControlUpdate::Enabled {
        external_key_ids: keys,
    });
    let expected = json!({"cmek": {"type": "enabled", "external_key_ids": {"eu": null}}});
    assert_eq!(serde_json::to_value(update).unwrap(), expected);
}
