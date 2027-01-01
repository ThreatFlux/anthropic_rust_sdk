//! Security and data settings.

use crate::harness::{check, typed};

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
