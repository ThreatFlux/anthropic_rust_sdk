//! Claude Managed Agents.

use crate::harness::{check, check_stream, typed};
use serde_json::Value;

#[tokio::test]
async fn agents() {
    check("agents.create", |c, body| async move {
        c.agents().create(typed(body), None).await
    })
    .await;
    check("agents.retrieve", |c, _| async move {
        c.agents().get("agent_id", None).await
    })
    .await;
    check("agents.update", |c, body| async move {
        c.agents().update("agent_id", typed(body), None).await
    })
    .await;
    check("agents.list", |c, _| async move {
        c.agents().list(None, None).await
    })
    .await;
    check("agents.archive", |c, _| async move {
        c.agents().archive("agent_id", None).await
    })
    .await;
    check("agents.versions.list", |c, _| async move {
        c.agents().versions("agent_id").list(None, None).await
    })
    .await;
}

#[tokio::test]
async fn environments() {
    check("environments.create", |c, body| async move {
        c.environments().create(typed(body), None).await
    })
    .await;
    check("environments.retrieve", |c, _| async move {
        c.environments().get("environment_id", None).await
    })
    .await;
    check("environments.update", |c, body| async move {
        c.environments()
            .update("environment_id", typed(body), None)
            .await
    })
    .await;
    check("environments.list", |c, _| async move {
        c.environments().list(None, None).await
    })
    .await;
    check("environments.delete", |c, _| async move {
        c.environments().delete("environment_id", None).await
    })
    .await;
    check("environments.archive", |c, _| async move {
        c.environments().archive("environment_id", None).await
    })
    .await;
}

#[tokio::test]
async fn read_environments_work() {
    check("environments.work.retrieve", |c, _| async move {
        c.environments()
            .work("environment_id")
            .get("work_id", None)
            .await
    })
    .await;
    check("environments.work.list", |c, _| async move {
        c.environments()
            .work("environment_id")
            .list(None, None)
            .await
    })
    .await;
}

#[tokio::test]
async fn change_environments_work() {
    check("environments.work.update", |c, body| async move {
        c.environments()
            .work("environment_id")
            .update("work_id", typed(body), None)
            .await
    })
    .await;
    check("environments.work.ack", |c, _| async move {
        c.environments()
            .work("environment_id")
            .ack("work_id", None)
            .await
    })
    .await;
    check("environments.work.heartbeat", |c, _| async move {
        c.environments()
            .work("environment_id")
            .heartbeat("work_id", None, None)
            .await
    })
    .await;
    check("environments.work.poll", |c, _| async move {
        c.environments()
            .work("environment_id")
            .poll(None, None, None)
            .await
    })
    .await;
    check("environments.work.stats", |c, _| async move {
        c.environments().work("environment_id").stats(None).await
    })
    .await;
    check("environments.work.stop", |c, body| async move {
        c.environments()
            .work("environment_id")
            .stop("work_id", typed(body), None)
            .await
    })
    .await;
}

#[tokio::test]
async fn sessions_events() {
    check("sessions.events.list", |c, _| async move {
        c.sessions().events("session_id").list(None, None).await
    })
    .await;
}

#[tokio::test]
async fn sessions_resources() {
    check("sessions.resources.retrieve", |c, _| async move {
        c.sessions()
            .resources("session_id")
            .get("resource_id", None)
            .await
    })
    .await;
    check("sessions.resources.update", |c, body| async move {
        c.sessions()
            .resources("session_id")
            .update("resource_id", typed(body), None)
            .await
    })
    .await;
    check("sessions.resources.list", |c, _| async move {
        c.sessions().resources("session_id").list(None, None).await
    })
    .await;
    check("sessions.resources.delete", |c, _| async move {
        c.sessions()
            .resources("session_id")
            .delete("resource_id", None)
            .await
    })
    .await;
    check("sessions.resources.add", |c, _| async move {
        c.sessions()
            .resources("session_id")
            .add_file(
                "file_011CNha8iCJcU1wXNR6q4V8w",
                Some("/uploads/receipt.pdf"),
                None,
            )
            .await
    })
    .await;
}

#[tokio::test]
async fn sessions() {
    check("sessions.create", |c, body| async move {
        c.sessions().create(typed(body), None).await
    })
    .await;
    check("sessions.retrieve", |c, _| async move {
        c.sessions().get("session_id", None).await
    })
    .await;
    check("sessions.update", |c, body| async move {
        c.sessions().update("session_id", typed(body), None).await
    })
    .await;
    check("sessions.list", |c, _| async move {
        c.sessions().list(None, None).await
    })
    .await;
    check("sessions.delete", |c, _| async move {
        c.sessions().delete("session_id", None).await
    })
    .await;
    check("sessions.archive", |c, _| async move {
        c.sessions().archive("session_id", None).await
    })
    .await;
}

#[tokio::test]
async fn sessions_threads_events() {
    check("sessions.threads.events.list", |c, _| async move {
        c.sessions()
            .threads("session_id")
            .list_events("thread_id", None, None)
            .await
    })
    .await;
}

#[tokio::test]
async fn sessions_threads() {
    check("sessions.threads.retrieve", |c, _| async move {
        c.sessions()
            .threads("session_id")
            .get("thread_id", None)
            .await
    })
    .await;
    check("sessions.threads.list", |c, _| async move {
        c.sessions().threads("session_id").list(None, None).await
    })
    .await;
    check("sessions.threads.archive", |c, _| async move {
        c.sessions()
            .threads("session_id")
            .archive("thread_id", None)
            .await
    })
    .await;
}

#[tokio::test]
async fn deployment_runs() {
    check("deployment_runs.retrieve", |c, _| async move {
        c.deployments().runs().get("deployment_run_id", None).await
    })
    .await;
    check("deployment_runs.list", |c, _| async move {
        c.deployments().runs().list(None, None).await
    })
    .await;
}

#[tokio::test]
async fn deployments() {
    check("deployments.create", |c, body| async move {
        c.deployments().create(typed(body), None).await
    })
    .await;
    check("deployments.retrieve", |c, _| async move {
        c.deployments().get("deployment_id", None).await
    })
    .await;
    check("deployments.update", |c, body| async move {
        c.deployments()
            .update("deployment_id", typed(body), None)
            .await
    })
    .await;
    check("deployments.list", |c, _| async move {
        c.deployments().list(None, None).await
    })
    .await;
    check("deployments.archive", |c, _| async move {
        c.deployments().archive("deployment_id", None).await
    })
    .await;
    check("deployments.pause", |c, _| async move {
        c.deployments().pause("deployment_id", None).await
    })
    .await;
    check("deployments.run", |c, _| async move {
        c.deployments().run("deployment_id", None).await
    })
    .await;
    check("deployments.unpause", |c, _| async move {
        c.deployments().unpause("deployment_id", None).await
    })
    .await;
}

#[tokio::test]
async fn vaults_credentials() {
    check("vaults.credentials.create", |c, body| async move {
        c.vaults()
            .credentials("vault_id")
            .create(typed(body), None)
            .await
    })
    .await;
    check("vaults.credentials.retrieve", |c, _| async move {
        c.vaults()
            .credentials("vault_id")
            .get("credential_id", None)
            .await
    })
    .await;
    check("vaults.credentials.update", |c, body| async move {
        c.vaults()
            .credentials("vault_id")
            .update("credential_id", typed(body), None)
            .await
    })
    .await;
    check("vaults.credentials.list", |c, _| async move {
        c.vaults().credentials("vault_id").list(None, None).await
    })
    .await;
    check("vaults.credentials.delete", |c, _| async move {
        c.vaults()
            .credentials("vault_id")
            .delete("credential_id", None)
            .await
    })
    .await;
    check("vaults.credentials.archive", |c, _| async move {
        c.vaults()
            .credentials("vault_id")
            .archive("credential_id", None)
            .await
    })
    .await;
    check("vaults.credentials.mcp_oauth_validate", |c, _| async move {
        c.vaults()
            .credentials("vault_id")
            .mcp_oauth_validate("credential_id", None)
            .await
    })
    .await;
}

#[tokio::test]
async fn vaults() {
    check("vaults.create", |c, body| async move {
        c.vaults().create(typed(body), None).await
    })
    .await;
    check("vaults.retrieve", |c, _| async move {
        c.vaults().get("vault_id", None).await
    })
    .await;
    check("vaults.update", |c, body| async move {
        c.vaults().update("vault_id", typed(body), None).await
    })
    .await;
    check("vaults.list", |c, _| async move {
        c.vaults().list(None, None).await
    })
    .await;
    check("vaults.delete", |c, _| async move {
        c.vaults().delete("vault_id", None).await
    })
    .await;
    check("vaults.archive", |c, _| async move {
        c.vaults().archive("vault_id", None).await
    })
    .await;
}

#[tokio::test]
async fn memory_stores_memories() {
    check("memory_stores.memories.create", |c, body| async move {
        c.memory_stores()
            .memories("memory_store_id")
            .create(typed(body), None, None)
            .await
    })
    .await;
    check("memory_stores.memories.retrieve", |c, _| async move {
        c.memory_stores()
            .memories("memory_store_id")
            .get("memory_id", None, None)
            .await
    })
    .await;
    check("memory_stores.memories.update", |c, body| async move {
        c.memory_stores()
            .memories("memory_store_id")
            .update("memory_id", typed(body), None, None)
            .await
    })
    .await;
    check("memory_stores.memories.list", |c, _| async move {
        c.memory_stores()
            .memories("memory_store_id")
            .list(None, None)
            .await
    })
    .await;
    check("memory_stores.memories.delete", |c, _| async move {
        c.memory_stores()
            .memories("memory_store_id")
            .delete("memory_id", None, None)
            .await
    })
    .await;
}

#[tokio::test]
async fn memory_stores() {
    check("memory_stores.create", |c, body| async move {
        c.memory_stores().create(typed(body), None).await
    })
    .await;
    check("memory_stores.retrieve", |c, _| async move {
        c.memory_stores().get("memory_store_id", None).await
    })
    .await;
    check("memory_stores.update", |c, body| async move {
        c.memory_stores()
            .update("memory_store_id", typed(body), None)
            .await
    })
    .await;
    check("memory_stores.list", |c, _| async move {
        c.memory_stores().list(None, None).await
    })
    .await;
    check("memory_stores.delete", |c, _| async move {
        c.memory_stores().delete("memory_store_id", None).await
    })
    .await;
    check("memory_stores.archive", |c, _| async move {
        c.memory_stores().archive("memory_store_id", None).await
    })
    .await;
}

#[tokio::test]
async fn memory_stores_memory_versions() {
    check(
        "memory_stores.memory_versions.retrieve",
        |c, _| async move {
            c.memory_stores()
                .versions("memory_store_id")
                .get("memory_version_id", None, None)
                .await
        },
    )
    .await;
    check("memory_stores.memory_versions.list", |c, _| async move {
        c.memory_stores()
            .versions("memory_store_id")
            .list(None, None)
            .await
    })
    .await;
    check("memory_stores.memory_versions.redact", |c, _| async move {
        c.memory_stores()
            .versions("memory_store_id")
            .redact("memory_version_id", None)
            .await
    })
    .await;
}

#[tokio::test]
async fn session_events() {
    let events = |body: &Value| typed(&body["events"]);
    check("sessions.events.send", |c, body| async move {
        let api = c.sessions().events("session_id");
        api.send_all(events(body), None).await
    })
    .await;
    check_stream("sessions.events.stream", |c| async move {
        c.sessions().events("session_id").stream(None).await
    })
    .await;
    check_stream("sessions.threads.events.stream", |c| async move {
        let api = c.sessions().threads("session_id");
        api.stream_events("thread_id", None).await
    })
    .await;
}
