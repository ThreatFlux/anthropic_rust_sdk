//! A session's threads.

use super::session_events::open_stream;
use crate::streaming::SessionEventStream;
use crate::{
    api::resource::{route, Resource},
    client::{beta_headers, Client},
    error::Result,
    models::managed_agents::{
        EventDeltaType, SessionEvent, SessionThread, SessionThreadEventListParams,
        SessionThreadListParams,
    },
    types::{HttpMethod, PageStream, PaginationLimits, RequestOptions, TokenPage},
};

/// API client for session threads (`/v1/sessions/{session_id}/threads`).
#[derive(Clone)]
pub struct SessionThreadsApi {
    resource: Resource,
    session_id: String,
}

impl SessionThreadsApi {
    /// Create a client for the session with the given ID.
    pub fn new(client: Client, session_id: impl Into<String>) -> Self {
        Self {
            resource: Resource::workspace(client, &[beta_headers::MANAGED_AGENTS]),
            session_id: session_id.into(),
        }
    }

    /// Get a session thread.
    pub async fn get(
        &self,
        thread_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<SessionThread> {
        let path = route("/sessions/{}/threads/{}", &[&self.session_id, thread_id])?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// List session threads, one page at a time.
    pub async fn list(
        &self,
        params: Option<SessionThreadListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<SessionThread>> {
        let path = route("/sessions/{}/threads", &[&self.session_id])?;
        self.resource.list(&path, params.as_ref(), options).await
    }

    /// Walk every page of session threads, within the given limits.
    pub fn pages(
        &self,
        params: SessionThreadListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<SessionThread>> {
        let path = route("/sessions/{}/threads", &[&self.session_id])?;
        self.resource.pages(path, params, limits, options)
    }

    /// Archive a session thread.
    pub async fn archive(
        &self,
        thread_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<SessionThread> {
        let path = route(
            "/sessions/{}/threads/{}/archive",
            &[&self.session_id, thread_id],
        )?;
        self.resource
            .request(HttpMethod::Post, &path, options)
            .await
    }
}

impl SessionThreadsApi {
    /// List a thread's events, one page at a time.
    pub async fn list_events(
        &self,
        thread_id: &str,
        params: Option<SessionThreadEventListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<SessionEvent>> {
        let path = route(
            "/sessions/{}/threads/{}/events",
            &[&self.session_id, thread_id],
        )?;
        self.resource.list(&path, params.as_ref(), options).await
    }

    /// Walk every page of a thread's events, within the given limits.
    pub fn event_pages(
        &self,
        thread_id: &str,
        params: SessionThreadEventListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<SessionEvent>> {
        let path = route(
            "/sessions/{}/threads/{}/events",
            &[&self.session_id, thread_id],
        )?;
        self.resource.pages(path, params, limits, options)
    }

    /// Stream a thread's events as they happen.
    pub async fn stream_events(
        &self,
        thread_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<SessionEventStream> {
        self.stream_events_with_event_deltas(thread_id, &[], options)
            .await
    }

    /// Stream a thread's events, with some of them also in pieces while the
    /// agent is still writing them.
    pub async fn stream_events_with_event_deltas(
        &self,
        thread_id: &str,
        event_deltas: &[EventDeltaType],
        options: Option<RequestOptions>,
    ) -> Result<SessionEventStream> {
        let path = route(
            "/sessions/{}/threads/{}/stream",
            &[&self.session_id, thread_id],
        )?;
        open_stream(&self.resource, &path, event_deltas, options).await
    }
}
