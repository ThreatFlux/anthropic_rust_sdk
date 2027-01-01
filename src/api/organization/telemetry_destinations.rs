//! Where telemetry is sent.

use crate::{
    api::resource::{route, Resource},
    client::Client,
    error::Result,
    models::organization::{
        DeletedTelemetryDestination, DeletedTelemetryDestinationWorkspace, TelemetryDestination,
        TelemetryDestinationCreateRequest, TelemetryDestinationListParams,
        TelemetryDestinationTest, TelemetryDestinationUpdateRequest, TelemetryDestinationWorkspace,
        TelemetryDestinationWorkspaceListParams,
    },
    types::{HttpMethod, PageStream, PaginationLimits, RequestOptions, TokenPage},
};

/// API client for telemetry destinations (`/v1/organizations/telemetry_destinations`).
#[derive(Clone)]
pub struct TelemetryDestinationsApi {
    resource: Resource,
}

impl TelemetryDestinationsApi {
    /// Create a client.
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::admin(client, &[]),
        }
    }

    /// Create a telemetry destination.
    pub async fn create(
        &self,
        request: TelemetryDestinationCreateRequest,
        options: Option<RequestOptions>,
    ) -> Result<TelemetryDestination> {
        self.resource
            .send(
                HttpMethod::Post,
                "/organizations/telemetry_destinations",
                &request,
                options,
            )
            .await
    }

    /// Get a telemetry destination.
    pub async fn get(
        &self,
        destination_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<TelemetryDestination> {
        let path = route(
            "/organizations/telemetry_destinations/{}",
            &[destination_id],
        )?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Update a telemetry destination. Fields left out of the request keep their value.
    ///
    /// The headers are the exception: a new host or port of the endpoint removes
    /// them, so send them again.
    pub async fn update(
        &self,
        destination_id: &str,
        request: TelemetryDestinationUpdateRequest,
        options: Option<RequestOptions>,
    ) -> Result<TelemetryDestination> {
        let path = route(
            "/organizations/telemetry_destinations/{}",
            &[destination_id],
        )?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// List telemetry destinations, one page at a time.
    pub async fn list(
        &self,
        params: Option<TelemetryDestinationListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<TelemetryDestination>> {
        self.resource
            .list(
                "/organizations/telemetry_destinations",
                params.as_ref(),
                options,
            )
            .await
    }

    /// Walk every page of telemetry destinations, within the given limits.
    pub fn pages(
        &self,
        params: TelemetryDestinationListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<TelemetryDestination>> {
        self.resource.pages(
            "/organizations/telemetry_destinations".to_owned(),
            params,
            limits,
            options,
        )
    }

    /// Delete a telemetry destination.
    pub async fn delete(
        &self,
        destination_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeletedTelemetryDestination> {
        let path = route(
            "/organizations/telemetry_destinations/{}",
            &[destination_id],
        )?;
        self.resource
            .request(HttpMethod::Delete, &path, options)
            .await
    }

    /// Send a test trace.
    pub async fn test(
        &self,
        destination_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<TelemetryDestinationTest> {
        let path = route(
            "/organizations/telemetry_destinations/{}/test",
            &[destination_id],
        )?;
        self.resource
            .request(HttpMethod::Post, &path, options)
            .await
    }

    /// List the workspaces on a destination's list, one page at a time.
    pub async fn list_workspaces(
        &self,
        destination_id: &str,
        params: Option<TelemetryDestinationWorkspaceListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<TelemetryDestinationWorkspace>> {
        let path = route(
            "/organizations/telemetry_destinations/{}/workspaces",
            &[destination_id],
        )?;
        self.resource.list(&path, params.as_ref(), options).await
    }

    /// Walk every page of `list_workspaces`, within the given limits.
    pub fn workspace_pages(
        &self,
        destination_id: &str,
        params: TelemetryDestinationWorkspaceListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<TelemetryDestinationWorkspace>> {
        let path = route(
            "/organizations/telemetry_destinations/{}/workspaces",
            &[destination_id],
        )?;
        self.resource.pages(path, params, limits, options)
    }

    /// Put a workspace on a destination's list.
    pub async fn add_workspace(
        &self,
        destination_id: &str,
        workspace_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<TelemetryDestinationWorkspace> {
        let path = route(
            "/organizations/telemetry_destinations/{}/workspaces/{}",
            &[destination_id, workspace_id],
        )?;
        self.resource
            .request(HttpMethod::Post, &path, options)
            .await
    }

    /// Take a workspace off a destination's list.
    pub async fn remove_workspace(
        &self,
        destination_id: &str,
        workspace_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeletedTelemetryDestinationWorkspace> {
        let path = route(
            "/organizations/telemetry_destinations/{}/workspaces/{}",
            &[destination_id, workspace_id],
        )?;
        self.resource
            .request(HttpMethod::Delete, &path, options)
            .await
    }
}
