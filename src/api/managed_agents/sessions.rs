//! Sessions.

use super::session_events::validate_send_event;
use super::session_events::SessionEventsApi;
use super::session_resources::SessionResourcesApi;
use super::session_threads::SessionThreadsApi;
use crate::{
    api::resource::{route, Resource},
    client::{beta_headers, Client},
    error::Result,
    models::managed_agents::{
        DeletedSession, Session, SessionCreateRequest, SessionListParams, SessionUpdateRequest,
    },
    types::{HttpMethod, PageStream, PaginationLimits, RequestOptions, TokenPage},
};

/// API client for sessions (`/v1/sessions`).
#[derive(Clone)]
pub struct SessionsApi {
    resource: Resource,
}

impl SessionsApi {
    /// Create a client.
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::workspace(client, &[beta_headers::MANAGED_AGENTS]),
        }
    }

    /// A session's events.
    pub fn events(&self, session_id: impl Into<String>) -> SessionEventsApi {
        SessionEventsApi::new(self.resource.client().clone(), session_id)
    }

    /// The files, repositories and memory stores in a session's container.
    pub fn resources(&self, session_id: impl Into<String>) -> SessionResourcesApi {
        SessionResourcesApi::new(self.resource.client().clone(), session_id)
    }

    /// A session's threads.
    pub fn threads(&self, session_id: impl Into<String>) -> SessionThreadsApi {
        SessionThreadsApi::new(self.resource.client().clone(), session_id)
    }

    /// Create a session.
    pub async fn create(
        &self,
        request: SessionCreateRequest,
        options: Option<RequestOptions>,
    ) -> Result<Session> {
        for event in request.initial_events.iter().flatten() {
            validate_send_event(event)?;
        }
        self.resource
            .send(HttpMethod::Post, "/sessions", &request, options)
            .await
    }

    /// Get a session.
    pub async fn get(&self, session_id: &str, options: Option<RequestOptions>) -> Result<Session> {
        let path = route("/sessions/{}", &[session_id])?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Update a session. Fields left out of the request keep their value.
    pub async fn update(
        &self,
        session_id: &str,
        request: SessionUpdateRequest,
        options: Option<RequestOptions>,
    ) -> Result<Session> {
        let path = route("/sessions/{}", &[session_id])?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// List sessions, one page at a time.
    pub async fn list(
        &self,
        params: Option<SessionListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<Session>> {
        self.resource
            .list("/sessions", params.as_ref(), options)
            .await
    }

    /// Walk every page of sessions, within the given limits.
    pub fn pages(
        &self,
        params: SessionListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<Session>> {
        self.resource
            .pages("/sessions".to_owned(), params, limits, options)
    }

    /// Delete a session.
    pub async fn delete(
        &self,
        session_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeletedSession> {
        let path = route("/sessions/{}", &[session_id])?;
        self.resource
            .request(HttpMethod::Delete, &path, options)
            .await
    }

    /// Archive a session.
    pub async fn archive(
        &self,
        session_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<Session> {
        let path = route("/sessions/{}/archive", &[session_id])?;
        self.resource
            .request(HttpMethod::Post, &path, options)
            .await
    }
}

impl SessionsApi {
    /// Poll [`get`](Self::get) until the session is idle or has ended.
    pub async fn wait_until_idle(
        &self,
        session_id: &str,
        poll_interval: std::time::Duration,
        max_wait: std::time::Duration,
    ) -> Result<Session> {
        let start = std::time::Instant::now();
        loop {
            let session = self.get(session_id, None).await?;
            if session.is_resting() {
                return Ok(session);
            }
            if start.elapsed() >= max_wait {
                return Err(crate::error::AnthropicError::invalid_input(format!(
                    "Session {session_id} did not reach a resting state within timeout"
                )));
            }
            tokio::time::sleep(poll_interval).await;
        }
    }
}
