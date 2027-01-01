//! Claude in Slack.

use crate::harness::{check, check_with_query, typed};

#[tokio::test]
async fn read_claude_tag_slack_channels() {
    check(
        "organization.claude_tag.slack_channels.retrieve",
        |c, _| async move {
            c.admin()?
                .claude_tag_slack_channels()
                .get("id", None, None)
                .await
        },
    )
    .await;
    check_with_query(
        "organization.claude_tag.slack_channels.list",
        |c, q| async move {
            c.admin()?
                .claude_tag_slack_channels()
                .list(typed(&q), None)
                .await
        },
    )
    .await;
}

#[tokio::test]
async fn change_claude_tag_slack_channels() {
    check(
        "organization.claude_tag.slack_channels.create",
        |c, body| async move {
            c.admin()?
                .claude_tag_slack_channels()
                .create(typed(body), None)
                .await
        },
    )
    .await;
    check(
        "organization.claude_tag.slack_channels.update",
        |c, body| async move {
            c.admin()?
                .claude_tag_slack_channels()
                .update("id", typed(body), None)
                .await
        },
    )
    .await;
    check(
        "organization.claude_tag.slack_channels.delete",
        |c, _| async move {
            c.admin()?
                .claude_tag_slack_channels()
                .delete("id", None)
                .await
        },
    )
    .await;
}

#[tokio::test]
async fn claude_tag_slack_workspaces() {
    check(
        "organization.claude_tag.slack_workspaces.retrieve",
        |c, _| async move {
            c.admin()?
                .claude_tag_slack_workspaces()
                .get("id", None, None)
                .await
        },
    )
    .await;
    check(
        "organization.claude_tag.slack_workspaces.update",
        |c, body| async move {
            c.admin()?
                .claude_tag_slack_workspaces()
                .update("id", typed(body), None)
                .await
        },
    )
    .await;
    check(
        "organization.claude_tag.slack_workspaces.list",
        |c, _| async move {
            c.admin()?
                .claude_tag_slack_workspaces()
                .list(None, None)
                .await
        },
    )
    .await;
}

#[tokio::test]
async fn claude_tag_bundles() {
    check(
        "organization.claude_tag.bundles.create",
        |c, body| async move {
            c.admin()?
                .claude_tag_bundles()
                .create(typed(body), None)
                .await
        },
    )
    .await;
    check(
        "organization.claude_tag.bundles.retrieve",
        |c, _| async move { c.admin()?.claude_tag_bundles().get("bundle_id", None).await },
    )
    .await;
    check(
        "organization.claude_tag.bundles.update",
        |c, body| async move {
            c.admin()?
                .claude_tag_bundles()
                .update("bundle_id", typed(body), None)
                .await
        },
    )
    .await;
    check("organization.claude_tag.bundles.list", |c, _| async move {
        c.admin()?.claude_tag_bundles().list(None, None).await
    })
    .await;
}

#[tokio::test]
async fn read_claude_tag_bundles_credentials() {
    check(
        "organization.claude_tag.bundles.credentials.retrieve",
        |c, _| async move {
            c.admin()?
                .claude_tag_bundles()
                .credentials("bundle_id")
                .get("credential_id", None)
                .await
        },
    )
    .await;
    check(
        "organization.claude_tag.bundles.credentials.list",
        |c, _| async move {
            c.admin()?
                .claude_tag_bundles()
                .credentials("bundle_id")
                .list(None, None)
                .await
        },
    )
    .await;
}

#[tokio::test]
async fn change_claude_tag_bundles_credentials() {
    check(
        "organization.claude_tag.bundles.credentials.create",
        |c, body| async move {
            c.admin()?
                .claude_tag_bundles()
                .credentials("bundle_id")
                .create(typed(body), None)
                .await
        },
    )
    .await;
    check(
        "organization.claude_tag.bundles.credentials.update",
        |c, body| async move {
            c.admin()?
                .claude_tag_bundles()
                .credentials("bundle_id")
                .update("credential_id", typed(body), None)
                .await
        },
    )
    .await;
    check(
        "organization.claude_tag.bundles.credentials.delete",
        |c, _| async move {
            c.admin()?
                .claude_tag_bundles()
                .credentials("bundle_id")
                .delete("credential_id", None)
                .await
        },
    )
    .await;
}

#[tokio::test]
async fn read_claude_tag_bundles_domains() {
    check(
        "organization.claude_tag.bundles.domains.retrieve",
        |c, _| async move {
            c.admin()?
                .claude_tag_bundles()
                .domains("bundle_id")
                .get("domain_id", None)
                .await
        },
    )
    .await;
    check(
        "organization.claude_tag.bundles.domains.list",
        |c, _| async move {
            c.admin()?
                .claude_tag_bundles()
                .domains("bundle_id")
                .list(None, None)
                .await
        },
    )
    .await;
}

#[tokio::test]
async fn change_claude_tag_bundles_domains() {
    check(
        "organization.claude_tag.bundles.domains.create",
        |c, body| async move {
            c.admin()?
                .claude_tag_bundles()
                .domains("bundle_id")
                .create(typed(body), None)
                .await
        },
    )
    .await;
    check(
        "organization.claude_tag.bundles.domains.update",
        |c, body| async move {
            c.admin()?
                .claude_tag_bundles()
                .domains("bundle_id")
                .update("domain_id", typed(body), None)
                .await
        },
    )
    .await;
    check(
        "organization.claude_tag.bundles.domains.delete",
        |c, _| async move {
            c.admin()?
                .claude_tag_bundles()
                .domains("bundle_id")
                .delete("domain_id", None)
                .await
        },
    )
    .await;
}

#[tokio::test]
async fn claude_tag_bundles_plugins() {
    check(
        "organization.claude_tag.bundles.plugins.retrieve",
        |c, _| async move {
            c.admin()?
                .claude_tag_bundles()
                .get_plugins("bundle_id", None)
                .await
        },
    )
    .await;
    check(
        "organization.claude_tag.bundles.plugins.update",
        |c, body| async move {
            c.admin()?
                .claude_tag_bundles()
                .update_plugins("bundle_id", typed(body), None)
                .await
        },
    )
    .await;
}

#[tokio::test]
async fn claude_tag_bundles_repositories() {
    check(
        "organization.claude_tag.bundles.repositories.retrieve",
        |c, _| async move {
            c.admin()?
                .claude_tag_bundles()
                .get_repositories("bundle_id", None)
                .await
        },
    )
    .await;
    check(
        "organization.claude_tag.bundles.repositories.update",
        |c, body| async move {
            c.admin()?
                .claude_tag_bundles()
                .update_repositories("bundle_id", typed(body), None)
                .await
        },
    )
    .await;
}

#[tokio::test]
async fn claude_tag_bundles_targets() {
    check(
        "organization.claude_tag.bundles.targets.create",
        |c, body| async move {
            c.admin()?
                .claude_tag_bundles()
                .targets("bundle_id")
                .create(typed(body), None)
                .await
        },
    )
    .await;
    check(
        "organization.claude_tag.bundles.targets.retrieve",
        |c, _| async move {
            c.admin()?
                .claude_tag_bundles()
                .targets("bundle_id")
                .get("target_id", None)
                .await
        },
    )
    .await;
    check(
        "organization.claude_tag.bundles.targets.list",
        |c, _| async move {
            c.admin()?
                .claude_tag_bundles()
                .targets("bundle_id")
                .list(None, None)
                .await
        },
    )
    .await;
    check(
        "organization.claude_tag.bundles.targets.delete",
        |c, _| async move {
            c.admin()?
                .claude_tag_bundles()
                .targets("bundle_id")
                .delete("target_id", None)
                .await
        },
    )
    .await;
}
