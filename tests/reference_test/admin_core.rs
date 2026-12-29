//! The organization, its users, invites, API keys and workspaces.

use crate::harness::{check, typed};

#[tokio::test]
async fn users() {
    check("organization.retrieve", |c, _| async move {
        c.admin()?.organization().get(None).await
    })
    .await;
    check("organization.users.retrieve", |c, _| async move {
        c.admin()?.organization().get_user("user_id", None).await
    })
    .await;
    check("organization.users.update", |c, body| async move {
        c.admin()?
            .organization()
            .update_user("user_id", typed(body), None)
            .await
    })
    .await;
    check("organization.users.list", |c, _| async move {
        c.admin()?.organization().list_users(None, None).await
    })
    .await;
    check("organization.users.remove", |c, _| async move {
        c.admin()?.organization().delete_user("user_id", None).await
    })
    .await;
    check("organization.users.sign_out", |c, _| async move {
        c.admin()?
            .organization()
            .sign_out_user("user_id", None)
            .await
    })
    .await;
}

#[tokio::test]
async fn invites() {
    check("organization.invites.create", |c, body| async move {
        c.admin()?
            .organization()
            .create_invite(typed(body), None)
            .await
    })
    .await;
    check("organization.invites.retrieve", |c, _| async move {
        c.admin()?
            .organization()
            .get_invite("invite_id", None)
            .await
    })
    .await;
    check("organization.invites.list", |c, _| async move {
        c.admin()?.organization().list_invites(None, None).await
    })
    .await;
    check("organization.invites.delete", |c, _| async move {
        c.admin()?
            .organization()
            .delete_invite("invite_id", None)
            .await
    })
    .await;
}

#[tokio::test]
async fn api_keys() {
    check("organization.api_keys.retrieve", |c, _| async move {
        c.admin()?.api_keys().get("api_key_id", None, None).await
    })
    .await;
    check("organization.api_keys.update", |c, body| async move {
        c.admin()?
            .api_keys()
            .update("api_key_id", typed(body), None, None)
            .await
    })
    .await;
    check("organization.api_keys.list", |c, _| async move {
        c.admin()?.api_keys().list(None, None, None).await
    })
    .await;
}

#[tokio::test]
async fn workspaces() {
    check("organization.workspaces.create", |c, body| async move {
        c.admin()?.workspaces().create(typed(body), None).await
    })
    .await;
    check("organization.workspaces.retrieve", |c, _| async move {
        c.admin()?.workspaces().get("workspace_id", None).await
    })
    .await;
    check("organization.workspaces.update", |c, body| async move {
        c.admin()?
            .workspaces()
            .update("workspace_id", typed(body), None)
            .await
    })
    .await;
    check("organization.workspaces.list", |c, _| async move {
        c.admin()?.workspaces().list(None, None).await
    })
    .await;
    check("organization.workspaces.archive", |c, _| async move {
        c.admin()?.workspaces().archive("workspace_id", None).await
    })
    .await;
}

#[tokio::test]
async fn workspace_members() {
    check(
        "organization.workspaces.members.retrieve",
        |c, _| async move {
            c.admin()?
                .workspaces()
                .get_member("workspace_id", "user_id", None)
                .await
        },
    )
    .await;
    check(
        "organization.workspaces.members.update",
        |c, body| async move {
            c.admin()?
                .workspaces()
                .update_member("workspace_id", "user_id", typed(body), None)
                .await
        },
    )
    .await;
    check("organization.workspaces.members.list", |c, _| async move {
        c.admin()?
            .workspaces()
            .list_members("workspace_id", None, None)
            .await
    })
    .await;
    check(
        "organization.workspaces.members.add",
        |c, body| async move {
            c.admin()?
                .workspaces()
                .add_member("workspace_id", typed(body), None)
                .await
        },
    )
    .await;
    check(
        "organization.workspaces.members.remove",
        |c, _| async move {
            c.admin()?
                .workspaces()
                .remove_member("workspace_id", "user_id", None)
                .await
        },
    )
    .await;
}
