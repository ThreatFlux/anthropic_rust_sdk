//! Dreams and MCP Tunnels.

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

#[tokio::test]
async fn tunnels() {
    check("tunnels.create", |c, body| async move {
        c.tunnels().create(typed(body), None).await
    })
    .await;
    check("tunnels.retrieve", |c, _| async move {
        c.tunnels().get("tunnel_id", None).await
    })
    .await;
    check("tunnels.list", |c, _| async move {
        c.tunnels().list(None, None).await
    })
    .await;
    check("tunnels.archive", |c, _| async move {
        c.tunnels().archive("tunnel_id", None).await
    })
    .await;
    check("tunnels.reveal_token", |c, _| async move {
        c.tunnels().reveal_token("tunnel_id", None).await
    })
    .await;
    check("tunnels.rotate_token", |c, body| async move {
        c.tunnels()
            .rotate_token("tunnel_id", typed(body), None)
            .await
    })
    .await;
    check("tunnels.certificates.create", |c, body| async move {
        c.tunnels()
            .certificates("tunnel_id")
            .create(typed(body), None)
            .await
    })
    .await;
    check("tunnels.certificates.retrieve", |c, _| async move {
        c.tunnels()
            .certificates("tunnel_id")
            .get("certificate_id", None)
            .await
    })
    .await;
    check("tunnels.certificates.list", |c, _| async move {
        c.tunnels()
            .certificates("tunnel_id")
            .list(None, None, None)
            .await
    })
    .await;
    check("tunnels.certificates.archive", |c, _| async move {
        c.tunnels()
            .certificates("tunnel_id")
            .archive("certificate_id", None)
            .await
    })
    .await;
}
