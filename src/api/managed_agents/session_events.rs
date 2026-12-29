//! A session's events.

use crate::models::common::ContentBlock;
use crate::streaming::SessionEventStream;
use crate::{
    api::resource::{route, with_query, Resource},
    client::{beta_headers, Client},
    error::Result,
    models::managed_agents::{
        EventDeltaType, OutcomeRubric, SendEvent, SendSessionEvents, SessionEvent,
        SessionEventListParams, SessionEventSendRequest,
    },
    types::{HttpMethod, PageStream, PaginationLimits, RequestOptions, TokenPage},
};
use crate::{error::AnthropicError, models::common::DocumentSource};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// API client for a session's events: sending, listing and streaming them.
#[derive(Clone)]
pub struct SessionEventsApi {
    resource: Resource,
    session_id: String,
}

impl SessionEventsApi {
    /// Create a client for the session with the given ID.
    pub fn new(client: Client, session_id: impl Into<String>) -> Self {
        Self {
            resource: Resource::workspace(client, &[beta_headers::MANAGED_AGENTS]),
            session_id: session_id.into(),
        }
    }

    /// List session events, one page at a time.
    pub async fn list(
        &self,
        params: Option<SessionEventListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<SessionEvent>> {
        let path = route("/sessions/{}/events", &[&self.session_id])?;
        self.resource.list(&path, params.as_ref(), options).await
    }

    /// Walk every page of session events, within the given limits.
    pub fn pages(
        &self,
        params: SessionEventListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<SessionEvent>> {
        let path = route("/sessions/{}/events", &[&self.session_id])?;
        self.resource.pages(path, params, limits, options)
    }

    /// Send an event to the session.
    pub async fn send(
        &self,
        event: SendEvent,
        options: Option<RequestOptions>,
    ) -> Result<SendSessionEvents> {
        self.send_all(vec![event], options).await
    }

    /// Send several events in one request.
    ///
    /// User messages can hold text, images and documents. Other blocks that the
    /// SDK knows are refused before the request is sent.
    pub async fn send_all(
        &self,
        events: Vec<SendEvent>,
        options: Option<RequestOptions>,
    ) -> Result<SendSessionEvents> {
        for event in &events {
            validate_send_event(event)?;
        }
        let path = route("/sessions/{}/events", &[&self.session_id])?;
        let request = SessionEventSendRequest::new(events);
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// Stream the session's events as they happen.
    ///
    /// The stream starts with the next event. Open it before sending a message,
    /// and list the events to catch up after a dropped connection.
    ///
    /// ```rust,no_run
    /// use futures::StreamExt;
    /// use threatflux_anthropic_sdk::{
    ///     models::managed_agents::{SendEvent, SessionEvent},
    ///     Client,
    /// };
    ///
    /// # async fn example() -> threatflux_anthropic_sdk::Result<()> {
    /// let client = Client::from_env()?;
    /// let events = client.sessions().events("sesn_123");
    /// let mut stream = events.stream(None).await?;
    /// events.send(SendEvent::user_text("Hello"), None).await?;
    /// while let Some(event) = stream.next().await {
    ///     match event? {
    ///         SessionEvent::AgentMessage { content, .. } => println!("{content:?}"),
    ///         SessionEvent::SessionStatusIdle { stop_reason, .. } => {
    ///             println!("stopped: {stop_reason:?}");
    ///             break;
    ///         }
    ///         _ => {}
    ///     }
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn stream(&self, options: Option<RequestOptions>) -> Result<SessionEventStream> {
        self.stream_with_event_deltas(&[], options).await
    }

    /// Stream the session's events, with some of them also in pieces while the
    /// agent is still writing them.
    pub async fn stream_with_event_deltas(
        &self,
        event_deltas: &[EventDeltaType],
        options: Option<RequestOptions>,
    ) -> Result<SessionEventStream> {
        let path = route("/sessions/{}/events/stream", &[&self.session_id])?;
        open_stream(&self.resource, &path, event_deltas, options).await
    }

    /// Send a text message from the user.
    pub async fn send_user_message(
        &self,
        text: impl Into<String>,
        options: Option<RequestOptions>,
    ) -> Result<SendSessionEvents> {
        self.send(SendEvent::user_text(text), options).await
    }

    /// Stop what the session is doing.
    pub async fn interrupt(&self, options: Option<RequestOptions>) -> Result<SendSessionEvents> {
        self.send(SendEvent::interrupt(), options).await
    }

    /// Allow or deny a tool call that waits for confirmation.
    pub async fn confirm_tool(
        &self,
        tool_use_id: &str,
        approve: bool,
        options: Option<RequestOptions>,
    ) -> Result<SendSessionEvents> {
        self.send(SendEvent::confirm_tool(tool_use_id, approve), options)
            .await
    }

    /// Return the result of a custom tool.
    pub async fn custom_tool_result(
        &self,
        custom_tool_use_id: &str,
        content: Vec<ContentBlock>,
        options: Option<RequestOptions>,
    ) -> Result<SendSessionEvents> {
        self.send(
            SendEvent::custom_tool_result(custom_tool_use_id, content),
            options,
        )
        .await
    }

    /// Give the session an outcome to work toward.
    pub async fn define_outcome(
        &self,
        description: impl Into<String>,
        rubric: OutcomeRubric,
        options: Option<RequestOptions>,
    ) -> Result<SendSessionEvents> {
        self.send(SendEvent::define_outcome(description, rubric), options)
            .await
    }

    /// Add an instruction with system-prompt authority.
    pub async fn system_message(
        &self,
        text: impl Into<String>,
        options: Option<RequestOptions>,
    ) -> Result<SendSessionEvents> {
        self.send(SendEvent::system(text), options).await
    }
}

pub(super) async fn open_stream(
    resource: &Resource,
    path: &str,
    event_deltas: &[EventDeltaType],
    options: Option<RequestOptions>,
) -> Result<SessionEventStream> {
    let path = with_query(
        path,
        Some(&serde_json::json!({ "event_deltas": event_deltas })),
    )?;
    let response = resource
        .client()
        .request_stream(HttpMethod::Get, &path, None, resource.options(options))
        .await?;
    SessionEventStream::new(response).await
}

/// Refuse events that the SDK knows and the API would not accept.
///
/// Raw events ([`SendEvent::Unknown`]) are checked too, but sent as they are.
/// Serialize a request that can hold `initial_events`, and check those in the
/// body, however they got there. A body without them passes.
pub(super) fn body_with_initial_events(request: &impl Serialize) -> Result<Value> {
    let body = serde_json::to_value(request)?;
    if let Some(events) = body.get("initial_events") {
        let events = Vec::<SendEvent>::deserialize(events)
            .map_err(|_| AnthropicError::invalid_input("initial_events must be an array"))?;
        events.iter().try_for_each(validate_send_event)?;
    }
    Ok(body)
}

fn validate_send_event(event: &SendEvent) -> Result<()> {
    match event {
        SendEvent::UserMessage { content } => validate_user_content(content),
        SendEvent::Unknown(raw) => match serde_json::from_value(raw.clone())? {
            SendEvent::Unknown(_) => match raw.get("type").and_then(Value::as_str) {
                None => Err(AnthropicError::invalid_input(
                    "a session event needs a type",
                )),
                Some(kind) if SENDABLE.contains(&kind) => Err(AnthropicError::invalid_input(
                    format!("malformed {kind} event"),
                )),
                Some(_) => Ok(()),
            },
            known => validate_send_event(&known),
        },
        _ => Ok(()),
    }
}

/// The kinds of [`SendEvent`].
const SENDABLE: [&str; 7] = [
    "user.message",
    "user.interrupt",
    "user.tool_confirmation",
    "user.custom_tool_result",
    "user.define_outcome",
    "user.tool_result",
    "system.message",
];

fn validate_user_content(content: &[ContentBlock]) -> Result<()> {
    for block in content {
        // Reading the block back also finds known blocks that were built from
        // malformed JSON.
        match ContentBlock::raw(serde_json::to_value(block)?)? {
            ContentBlock::Text { .. } | ContentBlock::Image { .. } | ContentBlock::Unknown(_) => {}
            ContentBlock::Document { source, .. } => {
                if matches!(source, DocumentSource::Content { .. }) {
                    return Err(AnthropicError::invalid_input(
                        "Managed Agents user messages do not accept inline document content sources",
                    ));
                }
            }
            _ => {
                return Err(AnthropicError::invalid_input(
                    "unsupported known block in Managed Agents user message",
                ))
            }
        }
    }
    Ok(())
}
