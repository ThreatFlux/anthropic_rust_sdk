//! The contents of a session's container.

use crate::{
    api::resource::{route, Resource},
    client::{beta_headers, Client},
    error::Result,
    models::managed_agents::{
        DeletedSessionResource, FileResource, SessionResource, SessionResourceListParams,
        SessionResourceUpdateRequest,
    },
    types::{HttpMethod, PageStream, PaginationLimits, RequestOptions, TokenPage},
};
use serde_json::json;

/// API client for session resources (`/v1/sessions/{session_id}/resources`).
#[derive(Clone)]
pub struct SessionResourcesApi {
    resource: Resource,
    session_id: String,
}

impl SessionResourcesApi {
    /// Create a client for the session with the given ID.
    pub fn new(client: Client, session_id: impl Into<String>) -> Self {
        Self {
            resource: Resource::workspace(client, &[beta_headers::MANAGED_AGENTS]),
            session_id: session_id.into(),
        }
    }

    /// Get a session resource.
    pub async fn get(
        &self,
        resource_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<SessionResource> {
        let path = route(
            "/sessions/{}/resources/{}",
            &[&self.session_id, resource_id],
        )?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Replace the token of a repository.
    pub async fn update(
        &self,
        resource_id: &str,
        request: SessionResourceUpdateRequest,
        options: Option<RequestOptions>,
    ) -> Result<SessionResource> {
        let path = route(
            "/sessions/{}/resources/{}",
            &[&self.session_id, resource_id],
        )?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// List session resources, one page at a time.
    pub async fn list(
        &self,
        params: Option<SessionResourceListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<SessionResource>> {
        let path = route("/sessions/{}/resources", &[&self.session_id])?;
        self.resource.list(&path, params.as_ref(), options).await
    }

    /// Walk every page of session resources, within the given limits.
    pub fn pages(
        &self,
        params: SessionResourceListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<SessionResource>> {
        let path = route("/sessions/{}/resources", &[&self.session_id])?;
        self.resource.pages(path, params, limits, options)
    }

    /// Delete a session resource.
    pub async fn delete(
        &self,
        resource_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeletedSessionResource> {
        let path = route(
            "/sessions/{}/resources/{}",
            &[&self.session_id, resource_id],
        )?;
        self.resource
            .request(HttpMethod::Delete, &path, options)
            .await
    }

    /// Add a file to a session's container. The API picks the path when
    /// `mount_path` is `None`.
    pub async fn add_file(
        &self,
        file_id: &str,
        mount_path: Option<&str>,
        options: Option<RequestOptions>,
    ) -> Result<FileResource> {
        let path = route("/sessions/{}/resources", &[&self.session_id])?;
        let mut request = json!({ "type": "file", "file_id": file_id });
        if let Some(mount_path) = mount_path {
            request["mount_path"] = mount_path.into();
        }
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }
}
