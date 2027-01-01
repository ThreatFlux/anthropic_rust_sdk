//! Rate limits.

use crate::{
    api::resource::{route, Resource},
    client::Client,
    error::Result,
    models::organization::{
        RateLimit, RateLimitListParams, WorkspaceRateLimit, WorkspaceRateLimitListParams,
        WorkspaceRateLimitUpdateRequest,
    },
    types::{HttpMethod, PageStream, PaginationLimits, RequestOptions, TokenPage},
};

/// API client for rate limit of the organizations (`/v1/organizations/rate_limits`).
#[derive(Clone)]
pub struct RateLimitsApi {
    resource: Resource,
}

impl RateLimitsApi {
    /// Create a client.
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::admin(client, &[]),
        }
    }

    /// List rate limit of the organizations, one page at a time.
    pub async fn list(
        &self,
        params: Option<RateLimitListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<RateLimit>> {
        self.resource
            .list("/organizations/rate_limits", params.as_ref(), options)
            .await
    }

    /// Walk every page of rate limit of the organizations, within the given limits.
    pub fn pages(
        &self,
        params: RateLimitListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<RateLimit>> {
        self.resource.pages(
            "/organizations/rate_limits".to_owned(),
            params,
            limits,
            options,
        )
    }
}

/// API client for rate limit of the workspaces
/// (`/v1/organizations/workspaces/{workspace_id}/rate_limits`).
#[derive(Clone)]
pub struct WorkspaceRateLimitsApi {
    resource: Resource,
    workspace_id: String,
}

impl WorkspaceRateLimitsApi {
    /// Create a client for the workspace with the given ID.
    pub fn new(client: Client, workspace_id: impl Into<String>) -> Self {
        Self {
            resource: Resource::admin(client, &[]),
            workspace_id: workspace_id.into(),
        }
    }

    /// Set or clear limits of the workspace. Limits of other kinds keep their value.
    pub async fn update(
        &self,
        rate_limit_id: &str,
        request: WorkspaceRateLimitUpdateRequest,
        options: Option<RequestOptions>,
    ) -> Result<WorkspaceRateLimit> {
        let path = route(
            "/organizations/workspaces/{}/rate_limits/{}",
            &[&self.workspace_id, rate_limit_id],
        )?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// List the workspace's own rate limits, one page at a time.
    ///
    /// Set `include_inherited` to list those of the organization too.
    pub async fn list(
        &self,
        params: Option<WorkspaceRateLimitListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<WorkspaceRateLimit>> {
        let path = route(
            "/organizations/workspaces/{}/rate_limits",
            &[&self.workspace_id],
        )?;
        self.resource.list(&path, params.as_ref(), options).await
    }

    /// Walk every page of rate limit of the workspaces, within the given limits.
    pub fn pages(
        &self,
        params: WorkspaceRateLimitListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<WorkspaceRateLimit>> {
        let path = route(
            "/organizations/workspaces/{}/rate_limits",
            &[&self.workspace_id],
        )?;
        self.resource.pages(path, params, limits, options)
    }
}
