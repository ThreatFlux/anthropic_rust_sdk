//! Environments and their work queues.

use crate::{
    api::resource::{route, with_query, Resource},
    client::{beta_headers, Client},
    error::Result,
    models::managed_agents::{
        DeletedEnvironment, Environment, EnvironmentCreateRequest, EnvironmentListParams,
        EnvironmentUpdateRequest, EnvironmentWork, EnvironmentWorkHeartbeat,
        EnvironmentWorkHeartbeatParams, EnvironmentWorkListParams, EnvironmentWorkPollParams,
        EnvironmentWorkQueueStats, EnvironmentWorkStopRequest, EnvironmentWorkUpdateRequest,
    },
    types::{HttpMethod, PageStream, PaginationLimits, RequestOptions, TokenPage},
};

/// API client for environments (`/v1/environments`).
#[derive(Clone)]
pub struct EnvironmentsApi {
    resource: Resource,
}

impl EnvironmentsApi {
    /// Create a client.
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::workspace(client, &[beta_headers::MANAGED_AGENTS]),
        }
    }

    /// The work queue of a self-hosted environment.
    pub fn work(&self, environment_id: impl Into<String>) -> EnvironmentWorkApi {
        EnvironmentWorkApi::new(self.resource.client().clone(), environment_id)
    }

    /// Create an environment.
    pub async fn create(
        &self,
        request: EnvironmentCreateRequest,
        options: Option<RequestOptions>,
    ) -> Result<Environment> {
        self.resource
            .send(HttpMethod::Post, "/environments", &request, options)
            .await
    }

    /// Get an environment.
    pub async fn get(
        &self,
        environment_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<Environment> {
        let path = route("/environments/{}", &[environment_id])?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Update an environment. Fields left out of the request keep their value.
    pub async fn update(
        &self,
        environment_id: &str,
        request: EnvironmentUpdateRequest,
        options: Option<RequestOptions>,
    ) -> Result<Environment> {
        let path = route("/environments/{}", &[environment_id])?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// List environments, one page at a time.
    pub async fn list(
        &self,
        params: Option<EnvironmentListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<Environment>> {
        self.resource
            .list("/environments", params.as_ref(), options)
            .await
    }

    /// Walk every page of environments, within the given limits.
    pub fn pages(
        &self,
        params: EnvironmentListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<Environment>> {
        self.resource
            .pages("/environments".to_owned(), params, limits, options)
    }

    /// Delete an environment.
    pub async fn delete(
        &self,
        environment_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeletedEnvironment> {
        let path = route("/environments/{}", &[environment_id])?;
        self.resource
            .request(HttpMethod::Delete, &path, options)
            .await
    }

    /// Archive an environment.
    pub async fn archive(
        &self,
        environment_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<Environment> {
        let path = route("/environments/{}/archive", &[environment_id])?;
        self.resource
            .request(HttpMethod::Post, &path, options)
            .await
    }
}

/// API client for the work queue of a self-hosted environment.
#[derive(Clone)]
pub struct EnvironmentWorkApi {
    resource: Resource,
    environment_id: String,
}

impl EnvironmentWorkApi {
    /// Create a client for the environment with the given ID.
    pub fn new(client: Client, environment_id: impl Into<String>) -> Self {
        Self {
            resource: Resource::workspace(client, &[beta_headers::MANAGED_AGENTS]),
            environment_id: environment_id.into(),
        }
    }

    /// Get a work item.
    pub async fn get(
        &self,
        work_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<EnvironmentWork> {
        let path = route("/environments/{}/work/{}", &[&self.environment_id, work_id])?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Update a work item. Fields left out of the request keep their value.
    pub async fn update(
        &self,
        work_id: &str,
        request: EnvironmentWorkUpdateRequest,
        options: Option<RequestOptions>,
    ) -> Result<EnvironmentWork> {
        let path = route("/environments/{}/work/{}", &[&self.environment_id, work_id])?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// List work items, one page at a time.
    pub async fn list(
        &self,
        params: Option<EnvironmentWorkListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<EnvironmentWork>> {
        let path = route("/environments/{}/work", &[&self.environment_id])?;
        self.resource.list(&path, params.as_ref(), options).await
    }

    /// Walk every page of work items, within the given limits.
    pub fn pages(
        &self,
        params: EnvironmentWorkListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<EnvironmentWork>> {
        let path = route("/environments/{}/work", &[&self.environment_id])?;
        self.resource.pages(path, params, limits, options)
    }

    /// Acknowledge a polled item, so that no other worker gets it.
    pub async fn ack(
        &self,
        work_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<EnvironmentWork> {
        let path = route(
            "/environments/{}/work/{}/ack",
            &[&self.environment_id, work_id],
        )?;
        self.resource
            .request(HttpMethod::Post, &path, options)
            .await
    }

    /// Extend the lease of an item that is still being worked on.
    pub async fn heartbeat(
        &self,
        work_id: &str,
        params: Option<EnvironmentWorkHeartbeatParams>,
        options: Option<RequestOptions>,
    ) -> Result<EnvironmentWorkHeartbeat> {
        let path = route(
            "/environments/{}/work/{}/heartbeat",
            &[&self.environment_id, work_id],
        )?;
        let path = with_query(&path, params.as_ref())?;
        self.resource
            .request(HttpMethod::Post, &path, options)
            .await
    }

    /// Take the next item from the queue, or `None` when there is none.
    ///
    /// Acknowledge the item before working on it. `worker_id` names this worker
    /// in the queue statistics.
    pub async fn poll(
        &self,
        worker_id: Option<&str>,
        params: Option<EnvironmentWorkPollParams>,
        options: Option<RequestOptions>,
    ) -> Result<Option<EnvironmentWork>> {
        let path = route("/environments/{}/work/poll", &[&self.environment_id])?;
        let path = with_query(&path, params.as_ref())?;
        let options = match worker_id {
            Some(id) => Some(
                options
                    .unwrap_or_default()
                    .with_header("Anthropic-Worker-ID", id),
            ),
            None => options,
        };
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Get how busy the queue is.
    pub async fn stats(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<EnvironmentWorkQueueStats> {
        let path = route("/environments/{}/work/stats", &[&self.environment_id])?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Ask for an item to be stopped.
    pub async fn stop(
        &self,
        work_id: &str,
        request: EnvironmentWorkStopRequest,
        options: Option<RequestOptions>,
    ) -> Result<EnvironmentWork> {
        let path = route(
            "/environments/{}/work/{}/stop",
            &[&self.environment_id, work_id],
        )?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }
}
