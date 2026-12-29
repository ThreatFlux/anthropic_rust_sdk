//! Compliance review.

use crate::support::*;
use serde_json::{json, Value};
use threatflux_anthropic_sdk::{models::compliance::*, Timestamp};

#[tokio::test]
async fn compliance_review_uses_the_admin_key_and_time_filters() {
    let (client, server) = json_server(empty_page()).await;
    let since: Timestamp = "2026-12-01T00:00:00Z".parse().unwrap();
    let params = ReviewCaseListParams::new()
        .updated_at_gte(since)
        .order("asc")
        .order_by("updated_at");
    let api = client.compliance_review();
    api.list_cases(Some(params), None).await.unwrap();
    let request = only_request(&server).await;
    assert_eq!(request.headers["x-api-key"], "sk-ant-admin-test");
    let expected = [
        ("order", "asc"),
        ("order_by", "updated_at"),
        ("updated_at[gte]", "2026-12-01T00:00:00Z"),
    ];
    assert_eq!(query(&request), pairs(&expected));
}

#[test]
fn a_closed_case_says_why() {
    let status: ReviewCaseStatus =
        serde_json::from_value(json!({"type": "closed", "reason": {"type": "window_ended"}}))
            .unwrap();
    let ReviewCaseStatus::Closed { reason } = status else {
        panic!("{status:?}");
    };
    assert_eq!(reason.kind.as_str(), "window_ended");
    let conclusion = ReviewDetermination::from("no_violation");
    assert_eq!(conclusion, ReviewDetermination::NoViolation);
}

#[test]
fn a_review_item_keeps_the_stored_message_and_can_type_it() {
    let exchanges: Vec<Value> =
        serde_json::from_str(include_str!("../fixtures/reference/compliance.json")).unwrap();
    let documented = exchanges
        .into_iter()
        .find(|exchange| exchange["operation"] == "compliance.review.items.retrieve")
        .unwrap();
    let item: ReviewItem = serde_json::from_value(documented["response"].clone()).unwrap();
    let ReviewItemDetails::Message(details) = &item.details else {
        panic!("{item:?}");
    };
    let message = details.content.as_ref().unwrap().message().unwrap();
    assert_eq!(message.unwrap().text(), "Hi! My name is Claude.");
}
