//! Compliance review.

use crate::harness::{check, typed};

#[tokio::test]
async fn review() {
    check("compliance.review.cases.retrieve", |c, _| async move {
        c.compliance_review().get_case("case_id", None).await
    })
    .await;
    check("compliance.review.cases.list", |c, _| async move {
        c.compliance_review().list_cases(None, None).await
    })
    .await;
    check("compliance.review.cases.respond", |c, body| async move {
        c.compliance_review()
            .respond_to_case("case_id", typed(body), None)
            .await
    })
    .await;
    check("compliance.review.notices.list", |c, _| async move {
        c.compliance_review().list_notices(None, None).await
    })
    .await;
    check("compliance.review.items.retrieve", |c, _| async move {
        c.compliance_review().get_item("item_id", None).await
    })
    .await;
}
