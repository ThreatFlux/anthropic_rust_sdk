//! Deployments and their runs.

use super::session_events::body_with_initial_events;
use crate::{
    api::resource::{route, Resource},
    client::{beta_headers, Client},
    error::Result,
    models::managed_agents::{
        Deployment, DeploymentCreateRequest, DeploymentListParams, DeploymentRun,
        DeploymentRunListParams, DeploymentUpdateRequest,
    },
    types::{HttpMethod, PageStream, PaginationLimits, RequestOptions, TokenPage},
};

/// API client for deployment runs (`/v1/deployment_runs`).
#[derive(Clone)]
pub struct DeploymentRunsApi {
    resource: Resource,
}

impl DeploymentRunsApi {
    /// Create a client.
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::workspace(client, &[beta_headers::MANAGED_AGENTS]),
        }
    }

    /// Get a deployment run.
    pub async fn get(
        &self,
        deployment_run_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeploymentRun> {
        let path = route("/deployment_runs/{}", &[deployment_run_id])?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// List deployment runs, one page at a time.
    pub async fn list(
        &self,
        params: Option<DeploymentRunListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<DeploymentRun>> {
        self.resource
            .list("/deployment_runs", params.as_ref(), options)
            .await
    }

    /// Walk every page of deployment runs, within the given limits.
    pub fn pages(
        &self,
        params: DeploymentRunListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<DeploymentRun>> {
        self.resource
            .pages("/deployment_runs".to_owned(), params, limits, options)
    }
}

/// API client for deployments (`/v1/deployments`).
#[derive(Clone)]
pub struct DeploymentsApi {
    resource: Resource,
}

impl DeploymentsApi {
    /// Create a client.
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::workspace(client, &[beta_headers::MANAGED_AGENTS]),
        }
    }

    /// The runs of all deployments. Filter by `deployment_id` for a single one.
    pub fn runs(&self) -> DeploymentRunsApi {
        DeploymentRunsApi::new(self.resource.client().clone())
    }

    /// Create a deployment.
    pub async fn create(
        &self,
        request: DeploymentCreateRequest,
        options: Option<RequestOptions>,
    ) -> Result<Deployment> {
        let body = body_with_initial_events(&request)?;
        self.resource
            .send(HttpMethod::Post, "/deployments", &body, options)
            .await
    }

    /// Get a deployment.
    pub async fn get(
        &self,
        deployment_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<Deployment> {
        let path = route("/deployments/{}", &[deployment_id])?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Update a deployment. Fields left out of the request keep their value.
    pub async fn update(
        &self,
        deployment_id: &str,
        request: DeploymentUpdateRequest,
        options: Option<RequestOptions>,
    ) -> Result<Deployment> {
        let path = route("/deployments/{}", &[deployment_id])?;
        let body = body_with_initial_events(&request)?;
        self.resource
            .send(HttpMethod::Post, &path, &body, options)
            .await
    }

    /// List deployments, one page at a time.
    pub async fn list(
        &self,
        params: Option<DeploymentListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<Deployment>> {
        self.resource
            .list("/deployments", params.as_ref(), options)
            .await
    }

    /// Walk every page of deployments, within the given limits.
    pub fn pages(
        &self,
        params: DeploymentListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<Deployment>> {
        self.resource
            .pages("/deployments".to_owned(), params, limits, options)
    }

    /// Archive a deployment.
    pub async fn archive(
        &self,
        deployment_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<Deployment> {
        let path = route("/deployments/{}/archive", &[deployment_id])?;
        self.resource
            .request(HttpMethod::Post, &path, options)
            .await
    }

    /// Pause a deployment, so that its schedule starts no more runs.
    pub async fn pause(
        &self,
        deployment_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<Deployment> {
        let path = route("/deployments/{}/pause", &[deployment_id])?;
        self.resource
            .request(HttpMethod::Post, &path, options)
            .await
    }

    /// Start a run by hand.
    pub async fn run(
        &self,
        deployment_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeploymentRun> {
        let path = route("/deployments/{}/run", &[deployment_id])?;
        self.resource
            .request(HttpMethod::Post, &path, options)
            .await
    }

    /// Resume a paused deployment.
    pub async fn unpause(
        &self,
        deployment_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<Deployment> {
        let path = route("/deployments/{}/unpause", &[deployment_id])?;
        self.resource
            .request(HttpMethod::Post, &path, options)
            .await
    }
}
