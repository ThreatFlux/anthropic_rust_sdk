//! User profiles.

use crate::harness::{check, typed};
use threatflux_anthropic_sdk::models::EligibilityListListParams;

#[tokio::test]
async fn profiles() {
    check("user_profiles.create", |c, body| async move {
        c.user_profiles().create(typed(body), None).await
    })
    .await;
    check("user_profiles.retrieve", |c, _| async move {
        c.user_profiles().get("user_profile_id", None).await
    })
    .await;
    check("user_profiles.update", |c, body| async move {
        c.user_profiles()
            .update("user_profile_id", typed(body), None)
            .await
    })
    .await;
    check("user_profiles.list", |c, _| async move {
        c.user_profiles().list(None, None).await
    })
    .await;
    check("user_profiles.delete", |c, _| async move {
        c.user_profiles().delete("user_profile_id", None).await
    })
    .await;
    check("user_profiles.create_enrollment_url", |c, _| async move {
        c.user_profiles()
            .create_enrollment_url("user_profile_id", None)
            .await
    })
    .await;
    check("user_profiles.action_urls.create", |c, body| async move {
        c.user_profiles()
            .create_action_url("user_profile_id", typed(body), None)
            .await
    })
    .await;
}

#[tokio::test]
async fn eligibility_lists() {
    check(
        "user_profiles.eligibility_lists.retrieve",
        |c, _| async move {
            c.user_profiles()
                .eligibility_lists()
                .get("eligibility_list_id", None)
                .await
        },
    )
    .await;
    check("user_profiles.eligibility_lists.list", |c, _| async move {
        c.user_profiles()
            .eligibility_lists()
            .list(EligibilityListListParams::new("policy"), None)
            .await
    })
    .await;
}

#[tokio::test]
async fn google_data_controls() {
    check(
        "user_profiles.providers.google.data_controls.retrieve",
        |c, _| async move {
            c.user_profiles()
                .google_data_controls("user_profile_id")
                .get(None)
                .await
        },
    )
    .await;
    check(
        "user_profiles.providers.google.data_controls.update",
        |c, body| async move {
            c.user_profiles()
                .google_data_controls("user_profile_id")
                .update(typed(body), None)
                .await
        },
    )
    .await;
}
