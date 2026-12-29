//! Activity, cost and usage.

use crate::harness::{check, check_with_query, typed};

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
