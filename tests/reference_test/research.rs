//! Dreams.

use crate::harness::{check, typed};

#[tokio::test]
async fn dreams() {
    check("dreams.create", |c, body| async move {
        c.dreams().create(typed(body), None).await
    })
    .await;
    check("dreams.retrieve", |c, _| async move {
        c.dreams().get("dream_id", None).await
    })
    .await;
    check("dreams.list", |c, _| async move {
        c.dreams().list(None, None).await
    })
    .await;
    check("dreams.archive", |c, _| async move {
        c.dreams().archive("dream_id", None).await
    })
    .await;
    check("dreams.cancel", |c, _| async move {
        c.dreams().cancel("dream_id", None).await
    })
    .await;
}
