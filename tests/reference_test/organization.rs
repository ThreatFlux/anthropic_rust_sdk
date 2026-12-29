//! Organization endpoints that take an Admin API key.

use crate::harness::{check, check_sent, check_with_query, typed};
use threatflux_anthropic_sdk::models::organization::PluginFile;

#[tokio::test]
async fn academy() {
    check("organization.academy.enrollments.list", |c, _| async move {
        c.admin()?.academy().enrollments(None, None).await
    })
    .await;
}

#[tokio::test]
async fn analytics_artifacts() {
    check_with_query("organization.analytics.artifacts.list", |c, q| async move {
        c.admin()?.analytics().artifacts(typed(&q), None).await
    })
    .await;
}

#[tokio::test]
async fn analytics_connectors() {
    check(
        "organization.analytics.connectors.list",
        |c, _| async move { c.admin()?.analytics().connectors(None, None).await },
    )
    .await;
}

#[tokio::test]
async fn analytics_cost() {
    check_with_query("organization.analytics.cost.list", |c, q| async move {
        c.admin()?.analytics().cost(typed(&q), None).await
    })
    .await;
}

#[tokio::test]
async fn analytics_cost_report() {
    check_with_query(
        "organization.analytics.cost_report.list",
        |c, q| async move { c.admin()?.analytics().cost_report(typed(&q), None).await },
    )
    .await;
}

#[tokio::test]
async fn analytics_plugins() {
    check("organization.analytics.plugins.list", |c, _| async move {
        c.admin()?.analytics().plugins(None, None).await
    })
    .await;
}

#[tokio::test]
async fn analytics_projects() {
    check("organization.analytics.projects.list", |c, _| async move {
        c.admin()?.analytics().projects(None, None).await
    })
    .await;
}

#[tokio::test]
async fn analytics_skills() {
    check("organization.analytics.skills.list", |c, _| async move {
        c.admin()?.analytics().skills(None, None).await
    })
    .await;
}

#[tokio::test]
async fn analytics_summaries() {
    check_with_query("organization.analytics.summaries.list", |c, q| async move {
        c.admin()?.analytics().summaries(typed(&q), None).await
    })
    .await;
}

#[tokio::test]
async fn analytics_usage() {
    check_with_query("organization.analytics.usage.list", |c, q| async move {
        c.admin()?.analytics().usage(typed(&q), None).await
    })
    .await;
}

#[tokio::test]
async fn analytics_usage_report() {
    check_with_query(
        "organization.analytics.usage_report.list",
        |c, q| async move { c.admin()?.analytics().usage_report(typed(&q), None).await },
    )
    .await;
}

#[tokio::test]
async fn analytics_user_cost_report() {
    check_with_query(
        "organization.analytics.user_cost_report.list",
        |c, q| async move {
            c.admin()?
                .analytics()
                .user_cost_report(typed(&q), None)
                .await
        },
    )
    .await;
}

#[tokio::test]
async fn analytics_user_usage_report() {
    check_with_query(
        "organization.analytics.user_usage_report.list",
        |c, q| async move {
            c.admin()?
                .analytics()
                .user_usage_report(typed(&q), None)
                .await
        },
    )
    .await;
}

#[tokio::test]
async fn analytics_users() {
    check("organization.analytics.users.list", |c, _| async move {
        c.admin()?.analytics().users(None, None).await
    })
    .await;
}

#[tokio::test]
async fn analytics_apps_chat_projects() {
    check(
        "organization.analytics.apps.chat.projects.list",
        |c, _| async move { c.admin()?.analytics().chat_projects(None, None).await },
    )
    .await;
}

#[tokio::test]
async fn apps_project_tag_keys() {
    check(
        "organization.apps.project_tag_keys.retrieve",
        |c, _| async move {
            c.admin()?
                .project_tags()
                .get_key("project_tag_key_id", None)
                .await
        },
    )
    .await;
    check(
        "organization.apps.project_tag_keys.list",
        |c, _| async move { c.admin()?.project_tags().list_keys(None, None).await },
    )
    .await;
}

#[tokio::test]
async fn apps_project_tag_keys_values() {
    check(
        "organization.apps.project_tag_keys.values.create",
        |c, body| async move {
            c.admin()?
                .project_tags()
                .create_value("project_tag_key_id", typed(body), None)
                .await
        },
    )
    .await;
    check(
        "organization.apps.project_tag_keys.values.list",
        |c, _| async move {
            c.admin()?
                .project_tags()
                .list_values("project_tag_key_id", None, None)
                .await
        },
    )
    .await;
}

#[tokio::test]
async fn apps_projects_tags() {
    check(
        "organization.apps.projects.tags.retrieve",
        |c, _| async move {
            c.admin()?
                .project_tags()
                .get_tags("claude_project_id", None)
                .await
        },
    )
    .await;
    check(
        "organization.apps.projects.tags.update",
        |c, body| async move {
            c.admin()?
                .project_tags()
                .update_tags("claude_project_id", typed(body), None)
                .await
        },
    )
    .await;
}

#[tokio::test]
async fn claude_code_managed_settings_configuration() {
    check(
        "organization.claude_code.managed_settings.configuration.retrieve",
        |c, _| async move {
            c.admin()?
                .claude_code_settings()
                .get_configuration(None)
                .await
        },
    )
    .await;
    check(
        "organization.claude_code.managed_settings.configuration.update",
        |c, body| async move {
            c.admin()?
                .claude_code_settings()
                .update_configuration(typed(body), None)
                .await
        },
    )
    .await;
}

#[tokio::test]
async fn claude_code_managed_settings_rbac_group_default() {
    check(
        "organization.claude_code.managed_settings.rbac_group_default.retrieve",
        |c, _| async move { c.admin()?.claude_code_settings().get_default(None).await },
    )
    .await;
    check(
        "organization.claude_code.managed_settings.rbac_group_default.update",
        |c, body| async move {
            c.admin()?
                .claude_code_settings()
                .update_default(typed(body), None)
                .await
        },
    )
    .await;
}

#[tokio::test]
async fn claude_code_managed_settings_rbac_groups() {
    check(
        "organization.claude_code.managed_settings.rbac_groups.retrieve",
        |c, _| async move {
            c.admin()?
                .claude_code_settings()
                .get_group("rbac_group_id", None)
                .await
        },
    )
    .await;
    check(
        "organization.claude_code.managed_settings.rbac_groups.list",
        |c, _| async move {
            c.admin()?
                .claude_code_settings()
                .list_groups(None, None)
                .await
        },
    )
    .await;
    check(
        "organization.claude_code.managed_settings.rbac_groups.delete",
        |c, _| async move {
            c.admin()?
                .claude_code_settings()
                .delete_group("rbac_group_id", None)
                .await
        },
    )
    .await;
    check(
        "organization.claude_code.managed_settings.rbac_groups.set",
        |c, body| async move {
            c.admin()?
                .claude_code_settings()
                .set_group("rbac_group_id", typed(body), None)
                .await
        },
    )
    .await;
}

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

#[tokio::test]
async fn compliance_settings() {
    check(
        "organization.compliance_settings.retrieve",
        |c, _| async move { c.admin()?.compliance_settings().get(None).await },
    )
    .await;
    check(
        "organization.compliance_settings.update",
        |c, body| async move {
            c.admin()?
                .compliance_settings()
                .update(typed(body), None)
                .await
        },
    )
    .await;
}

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
async fn external_keys() {
    check("organization.external_keys.create", |c, body| async move {
        c.admin()?.external_keys().create(typed(body), None).await
    })
    .await;
    check("organization.external_keys.retrieve", |c, _| async move {
        c.admin()?
            .external_keys()
            .get("external_key_id", None)
            .await
    })
    .await;
    check("organization.external_keys.update", |c, body| async move {
        c.admin()?
            .external_keys()
            .update("external_key_id", typed(body), None)
            .await
    })
    .await;
    check("organization.external_keys.list", |c, _| async move {
        c.admin()?.external_keys().list(None, None).await
    })
    .await;
    check("organization.external_keys.delete", |c, _| async move {
        c.admin()?
            .external_keys()
            .delete("external_key_id", None)
            .await
    })
    .await;
    check("organization.external_keys.validate", |c, _| async move {
        c.admin()?
            .external_keys()
            .validate("external_key_id", None)
            .await
    })
    .await;
}

#[tokio::test]
async fn read_external_storage() {
    check(
        "organization.external_storage.retrieve",
        |c, _| async move {
            c.admin()?
                .external_storage()
                .get("external_storage_id", None)
                .await
        },
    )
    .await;
    check("organization.external_storage.list", |c, _| async move {
        c.admin()?.external_storage().list(None, None).await
    })
    .await;
}

#[tokio::test]
async fn change_external_storage() {
    check(
        "organization.external_storage.create",
        |c, body| async move {
            c.admin()?
                .external_storage()
                .create(typed(body), None)
                .await
        },
    )
    .await;
    check(
        "organization.external_storage.update",
        |c, body| async move {
            c.admin()?
                .external_storage()
                .update("external_storage_id", typed(body), None)
                .await
        },
    )
    .await;
    check("organization.external_storage.delete", |c, _| async move {
        c.admin()?
            .external_storage()
            .delete("external_storage_id", None)
            .await
    })
    .await;
    check(
        "organization.external_storage.activate",
        |c, _| async move {
            c.admin()?
                .external_storage()
                .activate("external_storage_id", None)
                .await
        },
    )
    .await;
}

#[tokio::test]
async fn ip_allowlist() {
    check("organization.ip_allowlist.retrieve", |c, _| async move {
        c.admin()?.ip_allowlist().get(None).await
    })
    .await;
    check("organization.ip_allowlist.update", |c, body| async move {
        c.admin()?.ip_allowlist().update(typed(body), None).await
    })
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
async fn google_data_controls() {
    check(
        "organization.providers.google.projects.data_controls.retrieve",
        |c, _| async move {
            c.admin()?
                .google_data_controls()
                .get("project_number", None)
                .await
        },
    )
    .await;
    check(
        "organization.providers.google.projects.data_controls.update",
        |c, body| async move {
            c.admin()?
                .google_data_controls()
                .update("project_number", typed(body), None)
                .await
        },
    )
    .await;
}

#[tokio::test]
async fn rate_limits() {
    check("organization.rate_limits.list", |c, _| async move {
        c.admin()?.rate_limits().list(None, None).await
    })
    .await;
    check(
        "organization.workspaces.rate_limits.update",
        |c, body| async move {
            c.admin()?
                .workspace_rate_limits("workspace_id")
                .update("rate_limit_id", typed(body), None)
                .await
        },
    )
    .await;
    check(
        "organization.workspaces.rate_limits.list",
        |c, _| async move {
            c.admin()?
                .workspace_rate_limits("workspace_id")
                .list(None, None)
                .await
        },
    )
    .await;
}

#[tokio::test]
async fn rbac_groups_members() {
    check("organization.rbac_groups.members.list", |c, _| async move {
        c.admin()?
            .rbac_groups()
            .members("rbac_group_id")
            .list(None, None)
            .await
    })
    .await;
    check(
        "organization.rbac_groups.members.add",
        |c, body| async move {
            c.admin()?
                .rbac_groups()
                .members("rbac_group_id")
                .add(typed(body), None)
                .await
        },
    )
    .await;
    check(
        "organization.rbac_groups.members.remove",
        |c, _| async move {
            c.admin()?
                .rbac_groups()
                .members("rbac_group_id")
                .remove("user_id", None)
                .await
        },
    )
    .await;
}

#[tokio::test]
async fn rbac_groups() {
    check("organization.rbac_groups.create", |c, body| async move {
        c.admin()?.rbac_groups().create(typed(body), None).await
    })
    .await;
    check("organization.rbac_groups.retrieve", |c, _| async move {
        c.admin()?.rbac_groups().get("rbac_group_id", None).await
    })
    .await;
    check("organization.rbac_groups.update", |c, body| async move {
        c.admin()?
            .rbac_groups()
            .update("rbac_group_id", typed(body), None)
            .await
    })
    .await;
    check("organization.rbac_groups.list", |c, _| async move {
        c.admin()?.rbac_groups().list(None, None).await
    })
    .await;
    check("organization.rbac_groups.delete", |c, _| async move {
        c.admin()?.rbac_groups().delete("rbac_group_id", None).await
    })
    .await;
}

#[tokio::test]
async fn rbac_roles_permissions() {
    check(
        "organization.rbac_roles.permissions.list",
        |c, _| async move {
            c.admin()?
                .rbac_roles()
                .permissions("rbac_role_id", None, None)
                .await
        },
    )
    .await;
}

#[tokio::test]
async fn rbac_roles() {
    check("organization.rbac_roles.retrieve", |c, _| async move {
        c.admin()?.rbac_roles().get("rbac_role_id", None).await
    })
    .await;
    check("organization.rbac_roles.list", |c, _| async move {
        c.admin()?.rbac_roles().list(None, None).await
    })
    .await;
}

#[tokio::test]
async fn spend_limits_effective() {
    check(
        "organization.spend_limits.effective.list",
        |c, _| async move { c.admin()?.spend_limits().effective(None, None).await },
    )
    .await;
}

#[tokio::test]
async fn spend_limits_increase_requests() {
    check(
        "organization.spend_limits.increase_requests.retrieve",
        |c, _| async move {
            c.admin()?
                .spend_limits()
                .increase_requests()
                .get("spend_limit_increase_request_id", None)
                .await
        },
    )
    .await;
    check(
        "organization.spend_limits.increase_requests.list",
        |c, _| async move {
            c.admin()?
                .spend_limits()
                .increase_requests()
                .list(None, None)
                .await
        },
    )
    .await;
    check(
        "organization.spend_limits.increase_requests.approve",
        |c, body| async move {
            c.admin()?
                .spend_limits()
                .increase_requests()
                .approve("spend_limit_increase_request_id", typed(body), None)
                .await
        },
    )
    .await;
    check(
        "organization.spend_limits.increase_requests.deny",
        |c, body| async move {
            c.admin()?
                .spend_limits()
                .increase_requests()
                .deny("spend_limit_increase_request_id", typed(body), None)
                .await
        },
    )
    .await;
}

#[tokio::test]
async fn spend_limits() {
    check("organization.spend_limits.retrieve", |c, _| async move {
        c.admin()?.spend_limits().get("spend_limit_id", None).await
    })
    .await;
    check("organization.spend_limits.list", |c, _| async move {
        c.admin()?.spend_limits().list(None, None).await
    })
    .await;
    check("organization.spend_limits.delete", |c, _| async move {
        c.admin()?
            .spend_limits()
            .delete("spend_limit_id", None)
            .await
    })
    .await;
    check("organization.spend_limits.set", |c, body| async move {
        c.admin()?.spend_limits().set(typed(body), None).await
    })
    .await;
}

#[tokio::test]
async fn read_telemetry_destinations() {
    check(
        "organization.telemetry_destinations.retrieve",
        |c, _| async move {
            c.admin()?
                .telemetry_destinations()
                .get("destination_id", None)
                .await
        },
    )
    .await;
    check(
        "organization.telemetry_destinations.list",
        |c, _| async move { c.admin()?.telemetry_destinations().list(None, None).await },
    )
    .await;
}

#[tokio::test]
async fn change_telemetry_destinations() {
    check(
        "organization.telemetry_destinations.create",
        |c, body| async move {
            c.admin()?
                .telemetry_destinations()
                .create(typed(body), None)
                .await
        },
    )
    .await;
    check(
        "organization.telemetry_destinations.update",
        |c, body| async move {
            c.admin()?
                .telemetry_destinations()
                .update("destination_id", typed(body), None)
                .await
        },
    )
    .await;
    check(
        "organization.telemetry_destinations.delete",
        |c, _| async move {
            c.admin()?
                .telemetry_destinations()
                .delete("destination_id", None)
                .await
        },
    )
    .await;
    check(
        "organization.telemetry_destinations.test",
        |c, _| async move {
            c.admin()?
                .telemetry_destinations()
                .test("destination_id", None)
                .await
        },
    )
    .await;
}

#[tokio::test]
async fn telemetry_destinations_workspaces() {
    check(
        "organization.telemetry_destinations.workspaces.list",
        |c, _| async move {
            c.admin()?
                .telemetry_destinations()
                .list_workspaces("destination_id", None, None)
                .await
        },
    )
    .await;
    check(
        "organization.telemetry_destinations.workspaces.add",
        |c, _| async move {
            c.admin()?
                .telemetry_destinations()
                .add_workspace("destination_id", "workspace_id", None)
                .await
        },
    )
    .await;
    check(
        "organization.telemetry_destinations.workspaces.remove",
        |c, _| async move {
            c.admin()?
                .telemetry_destinations()
                .remove_workspace("destination_id", "workspace_id", None)
                .await
        },
    )
    .await;
}

#[tokio::test]
async fn webhook_endpoints() {
    check("organization.webhooks.create", |c, body| async move {
        c.admin()?
            .webhook_endpoints()
            .create(typed(body), None)
            .await
    })
    .await;
    check("organization.webhooks.retrieve", |c, _| async move {
        c.admin()?
            .webhook_endpoints()
            .get("webhook_endpoint_id", None)
            .await
    })
    .await;
    check("organization.webhooks.update", |c, body| async move {
        c.admin()?
            .webhook_endpoints()
            .update("webhook_endpoint_id", typed(body), None)
            .await
    })
    .await;
    check("organization.webhooks.list", |c, _| async move {
        c.admin()?.webhook_endpoints().list(None, None).await
    })
    .await;
    check("organization.webhooks.delete", |c, _| async move {
        c.admin()?
            .webhook_endpoints()
            .delete("webhook_endpoint_id", None)
            .await
    })
    .await;
    check(
        "organization.webhooks.regenerate_signing_secret",
        |c, _| async move {
            c.admin()?
                .webhook_endpoints()
                .regenerate_signing_secret("webhook_endpoint_id", None)
                .await
        },
    )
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
