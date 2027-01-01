//! Activity, usage and cost across the products.

use crate::{
    api::resource::{add_betas, Resource},
    client::{beta_headers, Client},
    error::Result,
    models::organization::{
        AnalyticsArtifactActivity, AnalyticsArtifactListParams, AnalyticsChatProjectActivity,
        AnalyticsChatProjectListParams, AnalyticsConnectorActivity, AnalyticsConnectorListParams,
        AnalyticsCostItem, AnalyticsCostListParams, AnalyticsCostReportBucket,
        AnalyticsCostReportListParams, AnalyticsPluginActivity, AnalyticsPluginListParams,
        AnalyticsProjectActivity, AnalyticsProjectListParams, AnalyticsSkillActivity,
        AnalyticsSkillListParams, AnalyticsSummary, AnalyticsSummaryListParams, AnalyticsUsageItem,
        AnalyticsUsageListParams, AnalyticsUsageReportBucket, AnalyticsUsageReportListParams,
        AnalyticsUserActivity, AnalyticsUserCostItem, AnalyticsUserCostReportListParams,
        AnalyticsUserListParams, AnalyticsUserUsageItem, AnalyticsUserUsageReportListParams,
    },
    types::{PageStream, PaginationLimits, RequestOptions, TokenPage},
};

/// API client for activity, usage and cost across the products (`/v1/organizations/analytics`).
#[derive(Clone)]
pub struct AnalyticsApi {
    resource: Resource,
}

impl AnalyticsApi {
    /// Create a client.
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::admin(client, &[]),
        }
    }

    /// Artifacts created on a day.
    pub async fn artifacts(
        &self,
        params: AnalyticsArtifactListParams,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<AnalyticsArtifactActivity>> {
        self.resource
            .list("/organizations/analytics/artifacts", Some(&params), options)
            .await
    }

    /// Walk every page of `artifacts`, within the given limits.
    pub fn artifact_pages(
        &self,
        params: AnalyticsArtifactListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<AnalyticsArtifactActivity>> {
        self.resource.pages(
            "/organizations/analytics/artifacts".to_owned(),
            params,
            limits,
            options,
        )
    }

    /// Use of connectors.
    pub async fn connectors(
        &self,
        params: Option<AnalyticsConnectorListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<AnalyticsConnectorActivity>> {
        self.resource
            .list(
                "/organizations/analytics/connectors",
                params.as_ref(),
                options,
            )
            .await
    }

    /// Walk every page of `connectors`, within the given limits.
    pub fn connector_pages(
        &self,
        params: AnalyticsConnectorListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<AnalyticsConnectorActivity>> {
        self.resource.pages(
            "/organizations/analytics/connectors".to_owned(),
            params,
            limits,
            options,
        )
    }

    /// Cost, in rows by any dimension.
    pub async fn cost(
        &self,
        params: AnalyticsCostListParams,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<AnalyticsCostItem>> {
        let options = add_betas(options, &[beta_headers::ANALYTICS_USAGE_COST]);
        self.resource
            .list("/organizations/analytics/cost", Some(&params), options)
            .await
    }

    /// Walk every page of `cost`, within the given limits.
    pub fn cost_pages(
        &self,
        params: AnalyticsCostListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<AnalyticsCostItem>> {
        let options = add_betas(options, &[beta_headers::ANALYTICS_USAGE_COST]);
        self.resource.pages(
            "/organizations/analytics/cost".to_owned(),
            params,
            limits,
            options,
        )
    }

    /// Cost in time buckets.
    pub async fn cost_report(
        &self,
        params: AnalyticsCostReportListParams,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<AnalyticsCostReportBucket>> {
        self.resource
            .list(
                "/organizations/analytics/cost_report",
                Some(&params),
                options,
            )
            .await
    }

    /// Walk every page of `cost_report`, within the given limits.
    pub fn cost_report_pages(
        &self,
        params: AnalyticsCostReportListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<AnalyticsCostReportBucket>> {
        self.resource.pages(
            "/organizations/analytics/cost_report".to_owned(),
            params,
            limits,
            options,
        )
    }

    /// Use of plugins.
    pub async fn plugins(
        &self,
        params: Option<AnalyticsPluginListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<AnalyticsPluginActivity>> {
        self.resource
            .list("/organizations/analytics/plugins", params.as_ref(), options)
            .await
    }

    /// Walk every page of `plugins`, within the given limits.
    pub fn plugin_pages(
        &self,
        params: AnalyticsPluginListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<AnalyticsPluginActivity>> {
        self.resource.pages(
            "/organizations/analytics/plugins".to_owned(),
            params,
            limits,
            options,
        )
    }

    /// Use of projects.
    pub async fn projects(
        &self,
        params: Option<AnalyticsProjectListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<AnalyticsProjectActivity>> {
        self.resource
            .list(
                "/organizations/analytics/projects",
                params.as_ref(),
                options,
            )
            .await
    }

    /// Walk every page of `projects`, within the given limits.
    pub fn project_pages(
        &self,
        params: AnalyticsProjectListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<AnalyticsProjectActivity>> {
        self.resource.pages(
            "/organizations/analytics/projects".to_owned(),
            params,
            limits,
            options,
        )
    }

    /// Use of skills.
    pub async fn skills(
        &self,
        params: Option<AnalyticsSkillListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<AnalyticsSkillActivity>> {
        self.resource
            .list("/organizations/analytics/skills", params.as_ref(), options)
            .await
    }

    /// Walk every page of `skills`, within the given limits.
    pub fn skill_pages(
        &self,
        params: AnalyticsSkillListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<AnalyticsSkillActivity>> {
        self.resource.pages(
            "/organizations/analytics/skills".to_owned(),
            params,
            limits,
            options,
        )
    }

    /// Active users and seats, day by day.
    pub async fn summaries(
        &self,
        params: AnalyticsSummaryListParams,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<AnalyticsSummary>> {
        self.resource
            .list("/organizations/analytics/summaries", Some(&params), options)
            .await
    }

    /// Walk every page of `summaries`, within the given limits.
    pub fn summary_pages(
        &self,
        params: AnalyticsSummaryListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<AnalyticsSummary>> {
        self.resource.pages(
            "/organizations/analytics/summaries".to_owned(),
            params,
            limits,
            options,
        )
    }

    /// Tokens, in rows by any dimension.
    pub async fn usage(
        &self,
        params: AnalyticsUsageListParams,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<AnalyticsUsageItem>> {
        let options = add_betas(options, &[beta_headers::ANALYTICS_USAGE_COST]);
        self.resource
            .list("/organizations/analytics/usage", Some(&params), options)
            .await
    }

    /// Walk every page of `usage`, within the given limits.
    pub fn usage_pages(
        &self,
        params: AnalyticsUsageListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<AnalyticsUsageItem>> {
        let options = add_betas(options, &[beta_headers::ANALYTICS_USAGE_COST]);
        self.resource.pages(
            "/organizations/analytics/usage".to_owned(),
            params,
            limits,
            options,
        )
    }

    /// Tokens in time buckets.
    pub async fn usage_report(
        &self,
        params: AnalyticsUsageReportListParams,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<AnalyticsUsageReportBucket>> {
        self.resource
            .list(
                "/organizations/analytics/usage_report",
                Some(&params),
                options,
            )
            .await
    }

    /// Walk every page of `usage_report`, within the given limits.
    pub fn usage_report_pages(
        &self,
        params: AnalyticsUsageReportListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<AnalyticsUsageReportBucket>> {
        self.resource.pages(
            "/organizations/analytics/usage_report".to_owned(),
            params,
            limits,
            options,
        )
    }

    /// Cost of each user.
    pub async fn user_cost_report(
        &self,
        params: AnalyticsUserCostReportListParams,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<AnalyticsUserCostItem>> {
        self.resource
            .list(
                "/organizations/analytics/user_cost_report",
                Some(&params),
                options,
            )
            .await
    }

    /// Walk every page of `user_cost_report`, within the given limits.
    pub fn user_cost_report_pages(
        &self,
        params: AnalyticsUserCostReportListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<AnalyticsUserCostItem>> {
        self.resource.pages(
            "/organizations/analytics/user_cost_report".to_owned(),
            params,
            limits,
            options,
        )
    }

    /// Tokens of each user.
    pub async fn user_usage_report(
        &self,
        params: AnalyticsUserUsageReportListParams,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<AnalyticsUserUsageItem>> {
        self.resource
            .list(
                "/organizations/analytics/user_usage_report",
                Some(&params),
                options,
            )
            .await
    }

    /// Walk every page of `user_usage_report`, within the given limits.
    pub fn user_usage_report_pages(
        &self,
        params: AnalyticsUserUsageReportListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<AnalyticsUserUsageItem>> {
        self.resource.pages(
            "/organizations/analytics/user_usage_report".to_owned(),
            params,
            limits,
            options,
        )
    }

    /// Activity of each user.
    pub async fn users(
        &self,
        params: Option<AnalyticsUserListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<AnalyticsUserActivity>> {
        self.resource
            .list("/organizations/analytics/users", params.as_ref(), options)
            .await
    }

    /// Walk every page of `users`, within the given limits.
    pub fn user_pages(
        &self,
        params: AnalyticsUserListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<AnalyticsUserActivity>> {
        self.resource.pages(
            "/organizations/analytics/users".to_owned(),
            params,
            limits,
            options,
        )
    }

    /// Use of projects in claude.ai chats.
    pub async fn chat_projects(
        &self,
        params: Option<AnalyticsChatProjectListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<AnalyticsChatProjectActivity>> {
        self.resource
            .list(
                "/organizations/analytics/apps/chat/projects",
                params.as_ref(),
                options,
            )
            .await
    }

    /// Walk every page of `chat_projects`, within the given limits.
    pub fn chat_project_pages(
        &self,
        params: AnalyticsChatProjectListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<AnalyticsChatProjectActivity>> {
        self.resource.pages(
            "/organizations/analytics/apps/chat/projects".to_owned(),
            params,
            limits,
            options,
        )
    }
}
