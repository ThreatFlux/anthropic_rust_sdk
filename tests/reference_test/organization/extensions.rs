//! Connectors and plugins.

use crate::harness::{check, check_sent, typed};
use threatflux_anthropic_sdk::models::organization::PluginFile;

#[tokio::test]
async fn connector_request_blocks() {
    check(
        "organization.connector_request_blocks.retrieve",
        |c, _| async move {
            c.admin()?
                .connector_request_blocks()
                .get("directory_connector_id", None, None)
                .await
        },
    )
    .await;
    check(
        "organization.connector_request_blocks.list",
        |c, _| async move { c.admin()?.connector_request_blocks().list(None, None).await },
    )
    .await;
    check(
        "organization.connector_request_blocks.delete",
        |c, _| async move {
            c.admin()?
                .connector_request_blocks()
                .delete("directory_connector_id", None)
                .await
        },
    )
    .await;
    check(
        "organization.connector_request_blocks.set",
        |c, _| async move {
            c.admin()?
                .connector_request_blocks()
                .set("directory_connector_id", None)
                .await
        },
    )
    .await;
}

#[tokio::test]
async fn connector_requests() {
    check(
        "organization.connector_requests.retrieve",
        |c, _| async move {
            c.admin()?
                .connector_requests()
                .get("directory_connector_id", None, None)
                .await
        },
    )
    .await;
    check("organization.connector_requests.list", |c, _| async move {
        c.admin()?.connector_requests().list(None, None).await
    })
    .await;
    check(
        "organization.connector_requests.approve",
        |c, _| async move {
            c.admin()?
                .connector_requests()
                .approve("directory_connector_id", None)
                .await
        },
    )
    .await;
    check(
        "organization.connector_requests.deny",
        |c, body| async move {
            c.admin()?
                .connector_requests()
                .deny("directory_connector_id", typed(body), None)
                .await
        },
    )
    .await;
}

#[tokio::test]
async fn connector_requests_requesters() {
    check(
        "organization.connector_requests.requesters.list",
        |c, _| async move {
            c.admin()?
                .connector_requests()
                .requesters("directory_connector_id", None, None)
                .await
        },
    )
    .await;
}

#[tokio::test]
async fn connectors() {
    check("organization.connectors.retrieve", |c, _| async move {
        c.admin()?
            .connectors()
            .get("connector_id", None, None)
            .await
    })
    .await;
    check("organization.connectors.list", |c, _| async move {
        c.admin()?.connectors().list(None, None).await
    })
    .await;
}

#[tokio::test]
async fn connectors_rbac_roles() {
    check(
        "organization.connectors.rbac_roles.list",
        |c, _| async move {
            c.admin()?
                .connectors()
                .rbac_roles("connector_id", None, None)
                .await
        },
    )
    .await;
}

#[tokio::test]
async fn plugin_marketplaces() {
    check(
        "organization.plugin_marketplaces.retrieve",
        |c, _| async move {
            c.admin()?
                .plugin_marketplaces()
                .get("marketplace_id", None, None)
                .await
        },
    )
    .await;
    check(
        "organization.plugin_marketplaces.update",
        |c, body| async move {
            c.admin()?
                .plugin_marketplaces()
                .update("marketplace_id", typed(body), None)
                .await
        },
    )
    .await;
    check("organization.plugin_marketplaces.list", |c, _| async move {
        c.admin()?.plugin_marketplaces().list(None, None).await
    })
    .await;
    check(
        "organization.plugin_marketplaces.validate_repository",
        |c, body| async move {
            c.admin()?
                .plugin_marketplaces()
                .validate_repository(typed(body), None)
                .await
        },
    )
    .await;
}

#[tokio::test]
async fn plugins_installation_settings() {
    check(
        "organization.plugins.installation_settings.update",
        |c, body| async move {
            c.admin()?
                .plugins()
                .installation_settings("plugin_id")
                .update("target", typed(body), None)
                .await
        },
    )
    .await;
    check(
        "organization.plugins.installation_settings.list",
        |c, _| async move {
            c.admin()?
                .plugins()
                .installation_settings("plugin_id")
                .list(None, None)
                .await
        },
    )
    .await;
    check(
        "organization.plugins.installation_settings.remove",
        |c, _| async move {
            c.admin()?
                .plugins()
                .installation_settings("plugin_id")
                .remove("target", None)
                .await
        },
    )
    .await;
}

#[tokio::test]
async fn plugins() {
    check("organization.plugins.retrieve", |c, _| async move {
        c.admin()?.plugins().get("plugin_id", None, None).await
    })
    .await;
    check("organization.plugins.update", |c, body| async move {
        c.admin()?
            .plugins()
            .update("plugin_id", typed(body), None)
            .await
    })
    .await;
    check("organization.plugins.list", |c, _| async move {
        c.admin()?.plugins().list(None, None).await
    })
    .await;
    check("organization.plugins.delete", |c, _| async move {
        c.admin()?.plugins().delete("plugin_id", None).await
    })
    .await;
}

#[tokio::test]
async fn plugins_shares() {
    check("organization.plugins.shares.list", |c, _| async move {
        c.admin()?.plugins().shares("plugin_id", None, None).await
    })
    .await;
}

#[tokio::test]
async fn plugins_versions() {
    check(
        "organization.plugins.versions.retrieve",
        |c, _| async move {
            c.admin()?
                .plugins()
                .versions("plugin_id")
                .get("version", None, None)
                .await
        },
    )
    .await;
    check("organization.plugins.versions.list", |c, _| async move {
        c.admin()?
            .plugins()
            .versions("plugin_id")
            .list(None, None)
            .await
    })
    .await;
}

#[tokio::test]
async fn plugin_uploads() {
    let files = || vec![PluginFile::new(".claude-plugin/plugin.json", "{}")];
    check("organization.plugins.create", |c, _| async move {
        c.admin()?
            .plugins()
            .create(files(), Some("marketplace_1"), Some("First"), None)
            .await
    })
    .await;
    check("organization.plugins.versions.create", |c, _| async move {
        c.admin()?
            .plugins()
            .versions("plugin_id")
            .create(files(), None, None)
            .await
    })
    .await;
    check(
        "organization.plugin_marketplaces.validate_archive",
        |c, _| async move {
            c.admin()?
                .plugin_marketplaces()
                .validate_archive(b"PK".to_vec(), None)
                .await
        },
    )
    .await;
    let archive = check_sent(
        "organization.plugins.versions.download",
        b"PK",
        |c| async move {
            c.admin()?
                .plugins()
                .versions("plugin_id")
                .download("version", None)
                .await
        },
    )
    .await;
    assert_eq!(archive, b"PK");
}
