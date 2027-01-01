//! Spend limits.

use crate::{
    api::resource::{add_betas, route, Resource},
    client::{beta_headers, Client},
    error::Result,
    models::organization::{
        ApprovedSpendLimitIncrease, DeletedSpendLimit, EffectiveSpendLimitListParams, SpendLimit,
        SpendLimitIncreaseRequest, SpendLimitIncreaseRequestApproveRequest,
        SpendLimitIncreaseRequestDenyRequest, SpendLimitIncreaseRequestListParams,
        SpendLimitListParams, SpendLimitSetRequest, SpendSummary,
    },
    types::{HttpMethod, PageStream, PaginationLimits, RequestOptions, TokenPage},
};

/// API client for spend limits (`/v1/organizations/spend_limits`).
#[derive(Clone)]
pub struct SpendLimitsApi {
    resource: Resource,
}

impl SpendLimitsApi {
    /// Create a client.
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::admin(client, &[]),
        }
    }

    /// Requests of members for a higher limit.
    pub fn increase_requests(&self) -> SpendLimitIncreaseRequestsApi {
        SpendLimitIncreaseRequestsApi::new(self.resource.client().clone())
    }

    /// List each member's limit and spend, one page at a time.
    pub async fn effective(
        &self,
        params: Option<EffectiveSpendLimitListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<SpendSummary>> {
        self.resource
            .list(
                "/organizations/spend_limits/effective",
                params.as_ref(),
                options,
            )
            .await
    }

    /// Walk every page of `effective`, within the given limits.
    pub fn effective_pages(
        &self,
        params: EffectiveSpendLimitListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<SpendSummary>> {
        self.resource.pages(
            "/organizations/spend_limits/effective".to_owned(),
            params,
            limits,
            options,
        )
    }

    /// Get a spend limit.
    pub async fn get(
        &self,
        spend_limit_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<SpendLimit> {
        let path = route("/organizations/spend_limits/{}", &[spend_limit_id])?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// List spend limits, one page at a time.
    pub async fn list(
        &self,
        params: Option<SpendLimitListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<SpendLimit>> {
        let options = add_betas(options, &[beta_headers::SPEND_LIMIT_READS]);
        self.resource
            .list("/organizations/spend_limits", params.as_ref(), options)
            .await
    }

    /// Walk every page of spend limits, within the given limits.
    pub fn pages(
        &self,
        params: SpendLimitListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<SpendLimit>> {
        let options = add_betas(options, &[beta_headers::SPEND_LIMIT_READS]);
        self.resource.pages(
            "/organizations/spend_limits".to_owned(),
            params,
            limits,
            options,
        )
    }

    /// Delete a spend limit.
    pub async fn delete(
        &self,
        spend_limit_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeletedSpendLimit> {
        let path = route("/organizations/spend_limits/{}", &[spend_limit_id])?;
        self.resource
            .request(HttpMethod::Delete, &path, options)
            .await
    }

    /// Set a spend limit, replacing the one with the same scope and period.
    pub async fn set(
        &self,
        request: SpendLimitSetRequest,
        options: Option<RequestOptions>,
    ) -> Result<SpendLimit> {
        self.resource
            .send(
                HttpMethod::Post,
                "/organizations/spend_limits",
                &request,
                options,
            )
            .await
    }
}

/// API client for request for a higher spend limits
/// (`/v1/organizations/spend_limit_increase_requests`).
#[derive(Clone)]
pub struct SpendLimitIncreaseRequestsApi {
    resource: Resource,
}

impl SpendLimitIncreaseRequestsApi {
    /// Create a client.
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::admin(client, &[]),
        }
    }

    /// Get a request for a higher spend limit.
    pub async fn get(
        &self,
        spend_limit_increase_request_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<SpendLimitIncreaseRequest> {
        let path = route(
            "/organizations/spend_limit_increase_requests/{}",
            &[spend_limit_increase_request_id],
        )?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// List request for a higher spend limits, one page at a time.
    pub async fn list(
        &self,
        params: Option<SpendLimitIncreaseRequestListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<SpendLimitIncreaseRequest>> {
        self.resource
            .list(
                "/organizations/spend_limit_increase_requests",
                params.as_ref(),
                options,
            )
            .await
    }

    /// Walk every page of request for a higher spend limits, within the given limits.
    pub fn pages(
        &self,
        params: SpendLimitIncreaseRequestListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<SpendLimitIncreaseRequest>> {
        self.resource.pages(
            "/organizations/spend_limit_increase_requests".to_owned(),
            params,
            limits,
            options,
        )
    }

    /// Approve a request and set the new limit.
    pub async fn approve(
        &self,
        spend_limit_increase_request_id: &str,
        request: SpendLimitIncreaseRequestApproveRequest,
        options: Option<RequestOptions>,
    ) -> Result<ApprovedSpendLimitIncrease> {
        let path = route(
            "/organizations/spend_limit_increase_requests/{}/approve",
            &[spend_limit_increase_request_id],
        )?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// Deny a request.
    pub async fn deny(
        &self,
        spend_limit_increase_request_id: &str,
        request: SpendLimitIncreaseRequestDenyRequest,
        options: Option<RequestOptions>,
    ) -> Result<SpendLimitIncreaseRequest> {
        let path = route(
            "/organizations/spend_limit_increase_requests/{}/deny",
            &[spend_limit_increase_request_id],
        )?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }
}
