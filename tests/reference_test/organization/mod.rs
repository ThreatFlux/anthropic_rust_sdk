//! Organization endpoints that take an Admin API key.

mod analytics;
mod claude_tag;
mod extensions;
mod settings;

use crate::harness::{check, typed};

#[tokio::test]
async fn academy() {
    check("organization.academy.enrollments.list", |c, _| async move {
        c.admin()?.academy().enrollments(None, None).await
    })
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
