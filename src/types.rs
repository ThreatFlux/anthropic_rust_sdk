//! Common types and utilities

use crate::error::AnthropicError;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// HTTP method enum
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpMethod {
    Get,
    Post,
    Put,
    Patch,
    Delete,
}

impl HttpMethod {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Patch => "PATCH",
            Self::Delete => "DELETE",
        }
    }
}

/// Remove the spaces and tabs around a header value, which HTTP does not count
/// as part of it. The SDK sends the value without them, so that a check here
/// reads what the server reads.
pub(crate) fn trim_header_value(value: &str) -> &str {
    value.trim_matches([' ', '\t'])
}

/// Request options for customizing API calls
#[derive(Debug, Clone, Default)]
pub struct RequestOptions {
    /// Custom headers to include in the request. The case of a name doesn't
    /// matter to HTTP, so a request is refused if two entries differ only in the
    /// case of the name and have different values.
    ///
    /// A header here replaces one that the SDK sets, such as the whole
    /// `anthropic-beta` list. To add to that list, use `beta_features`. Calls that
    /// take an Admin API key always send that key.
    pub headers: HashMap<String, String>,
    /// Limit for one attempt, response body included. Retries and the waits
    /// between them come on top, unless `no_retry` is set. It replaces the
    /// configured timeout. On a streamed response it ends the stream when it
    /// passes, even while data is arriving.
    pub timeout: Option<std::time::Duration>,
    /// Disable retries for this request
    pub no_retry: bool,
    /// Enable Files API beta feature
    pub enable_files_api: bool,
    /// Enable PDF support beta feature
    pub enable_pdf_support: bool,
    /// Enable prompt caching beta feature
    pub enable_prompt_caching: bool,
    /// Send the beta header for the 1M context window of retired Sonnet models. It
    /// has no effect since 2026-04-30
    pub enable_1m_context: bool,
    /// Enable thinking between tool calls on models before Claude 4.6
    pub enable_extended_thinking_tools: bool,
    /// Enable Skills API beta feature
    pub enable_skills_api: bool,
    /// Additional beta features to enable (will be comma-joined)
    pub beta_features: Vec<String>,
}

impl RequestOptions {
    /// Create new empty request options
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a custom header. It replaces one that was set before, whatever the
    /// case of the name, and one that the SDK sets. See
    /// [`headers`](Self::headers).
    pub fn with_header(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.set_header(key, value);
        self
    }

    pub(crate) fn set_header(&mut self, key: impl Into<String>, value: impl Into<String>) {
        let key = key.into();
        self.headers
            .retain(|name, _| !name.eq_ignore_ascii_case(&key));
        self.headers.insert(key, value.into());
    }

    /// The custom headers as they are sent. A header with two values is refused,
    /// since the order of the map would decide which one counts.
    pub(crate) fn checked_headers(&self) -> crate::Result<Vec<(&str, &str)>> {
        let mut seen = HashMap::with_capacity(self.headers.len());
        let mut headers = Vec::with_capacity(self.headers.len());
        for (name, value) in &self.headers {
            let value = trim_header_value(value);
            let earlier = seen.insert(name.to_ascii_lowercase(), value);
            if earlier.is_some_and(|earlier| earlier != value) {
                return Err(AnthropicError::invalid_input(format!(
                    "the header {} is set to two values",
                    name.to_ascii_lowercase()
                )));
            }
            headers.push((name.as_str(), value));
        }
        Ok(headers)
    }

    /// The value of a header, exactly as it is sent.
    pub(crate) fn header(&self, name: &str) -> crate::Result<Option<&str>> {
        let mut headers = self.checked_headers()?.into_iter();
        let found = headers.find(|(key, _)| key.eq_ignore_ascii_case(name));
        Ok(found.map(|(_, value)| value))
    }

    /// Select the workspace that the request acts on, by ID.
    ///
    /// Only a credential that can act on several workspaces needs this.
    pub fn with_workspace(self, workspace_id: impl Into<String>) -> Self {
        self.with_header("anthropic-workspace-id", workspace_id)
    }

    /// Set a custom timeout
    pub fn with_timeout(mut self, timeout: std::time::Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// Disable retries
    pub fn no_retry(mut self) -> Self {
        self.no_retry = true;
        self
    }

    /// Enable Files API beta feature
    pub fn with_files_api(mut self) -> Self {
        self.enable_files_api = true;
        self
    }

    /// Enable PDF support beta feature
    pub fn with_pdf_support(mut self) -> Self {
        self.enable_pdf_support = true;
        self
    }

    /// Enable prompt caching beta feature
    pub fn with_prompt_caching(mut self) -> Self {
        self.enable_prompt_caching = true;
        self
    }

    /// Send the beta header for the 1M context window of retired Sonnet models.
    #[deprecated(note = "has no effect since 2026-04-30; current models have a 1M window")]
    pub fn with_1m_context(mut self) -> Self {
        self.enable_1m_context = true;
        self
    }

    /// Enable thinking between tool calls on models before Claude 4.6.
    ///
    /// Sends [`beta_headers::INTERLEAVED_THINKING`](crate::client::beta_headers::INTERLEAVED_THINKING).
    /// Later models do this without a header.
    pub fn with_extended_thinking_tools(mut self) -> Self {
        self.enable_extended_thinking_tools = true;
        self
    }

    /// Enable Skills API beta feature
    pub fn with_skills_api(mut self) -> Self {
        self.enable_skills_api = true;
        self
    }

    /// Select the first version of the User Profiles API.
    #[deprecated(
        note = "User Profiles needs no header since 2026-10-20, and this one hides fields"
    )]
    #[allow(deprecated)]
    pub fn with_user_profiles(self) -> Self {
        self.with_beta_feature(crate::client::beta_headers::USER_PROFILES)
    }

    /// Enable Dreams research-preview API.
    pub fn with_dreaming(self) -> Self {
        self.with_beta_feature(crate::client::beta_headers::DREAMING)
    }

    /// Enable MCP Tunnels research-preview API.
    pub fn with_mcp_tunnels(self) -> Self {
        self.with_beta_feature(crate::client::beta_headers::MCP_TUNNELS)
    }

    /// Enable mid-conversation tool changes.
    pub fn with_mid_conversation_tool_changes(self) -> Self {
        self.with_beta_feature(crate::client::beta_headers::MID_CONVERSATION_TOOL_CHANGES)
    }

    /// Enable agent memory features.
    pub fn with_agent_memory(self) -> Self {
        self.with_beta_feature(crate::client::beta_headers::AGENT_MEMORY)
    }

    /// Add a custom beta feature
    pub fn with_beta_feature(mut self, feature: impl Into<String>) -> Self {
        self.beta_features.push(feature.into());
        self
    }

    /// Enable server-side refusal fallbacks (Claude Fable 5).
    pub fn with_server_side_fallback(self) -> Self {
        self.with_beta_feature(crate::client::beta_headers::SERVER_SIDE_FALLBACK)
    }

    /// Enable the thinking-token usage breakdown beta.
    pub fn with_thinking_token_count(self) -> Self {
        self.with_beta_feature(crate::client::beta_headers::THINKING_TOKEN_COUNT)
    }

    /// Enable agentic task budgets.
    pub fn with_task_budgets(self) -> Self {
        self.with_beta_feature(crate::client::beta_headers::TASK_BUDGETS)
    }

    /// Enable compaction at a token threshold, through `context_management`.
    pub fn with_compaction(self) -> Self {
        self.with_beta_feature(crate::client::beta_headers::COMPACTION)
    }

    /// Enable compaction on request, through `MessageRequest::compaction`.
    pub fn with_compaction_requests(self) -> Self {
        self.with_beta_feature(crate::client::beta_headers::COMPACTION_2026_09)
    }

    /// Enable conversation state kept by the API, through `MessageRequest::thread`.
    pub fn with_message_threads(self) -> Self {
        self.with_beta_feature(crate::client::beta_headers::MESSAGE_THREADS)
    }

    /// Enable continuing a stopped response, through `MessageRequest::resumption`.
    pub fn with_resumption(self) -> Self {
        self.with_beta_feature(crate::client::beta_headers::RESUMPTION)
    }

    /// Enable `effort` changes inside a conversation, through
    /// `Message::output_config` on a system message.
    pub fn with_mid_conversation_output_config(self) -> Self {
        self.with_beta_feature(crate::client::beta_headers::MID_CONVERSATION_OUTPUT_CONFIG)
    }

    /// Enable system messages that expire, through `Message::clear_at`.
    pub fn with_system_clear_at(self) -> Self {
        self.with_beta_feature(crate::client::beta_headers::MID_CONVERSATION_SYSTEM_CLEAR_AT)
    }

    /// Enable mid-conversation system messages.
    pub fn with_mid_conversation_system(self) -> Self {
        self.with_beta_feature(crate::client::beta_headers::MID_CONVERSATION_SYSTEM)
    }

    /// Enable the MCP client connector.
    pub fn with_mcp_client(self) -> Self {
        self.with_beta_feature(crate::client::beta_headers::MCP_CLIENT)
    }

    /// Enable the Managed Agents beta feature.
    pub fn with_managed_agents(self) -> Self {
        self.with_beta_feature(crate::client::beta_headers::MANAGED_AGENTS)
    }

    /// Options for a thinking budget on models before Claude 4.6.
    ///
    /// Above 32,000 tokens they enable thinking between tool calls. Set the budget
    /// itself on the request.
    pub fn for_claude_4_thinking(budget_tokens: u32) -> Self {
        let mut options = Self::new();
        if budget_tokens > 32000 {
            options = options.with_extended_thinking_tools();
        }
        options
    }

    /// Options that send the beta header for the 1M context window of retired
    /// Sonnet models. It has no effect since 2026-04-30.
    pub fn for_sonnet_4_large_context() -> Self {
        Self {
            enable_1m_context: true,
            ..Self::new()
        }
    }
}

/// Pagination parameters
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Pagination {
    /// Number of items to return per page
    pub limit: Option<u32>,
    /// Cursor for pagination
    pub after: Option<String>,
    /// Cursor for reverse pagination
    pub before: Option<String>,
}

impl Default for Pagination {
    fn default() -> Self {
        Self {
            limit: Some(20),
            after: None,
            before: None,
        }
    }
}

impl Pagination {
    /// Create new pagination with default limit
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the limit
    pub fn with_limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Set the after cursor
    pub fn with_after(mut self, after: impl Into<String>) -> Self {
        self.after = Some(after.into());
        self
    }

    /// Set the before cursor
    pub fn with_before(mut self, before: impl Into<String>) -> Self {
        self.before = Some(before.into());
        self
    }

    /// Validate the page size and mutually exclusive directional cursors.
    pub fn validate(&self) -> crate::error::Result<()> {
        if self.after.is_some() && self.before.is_some() {
            return Err(crate::error::AnthropicError::invalid_input(
                "Pagination cannot contain both after and before",
            ));
        }
        if self.limit == Some(0) {
            return Err(crate::error::AnthropicError::invalid_input(
                "Pagination limit must be positive",
            ));
        }
        if self.after.as_deref() == Some("") || self.before.as_deref() == Some("") {
            return Err(crate::error::AnthropicError::invalid_input(
                "Pagination cursors must not be empty",
            ));
        }
        Ok(())
    }

    /// The same checks for a list that pages by token, which has no reverse cursor.
    pub(crate) fn validate_forward(&self) -> crate::error::Result<()> {
        self.validate()?;
        if self.before.is_some() {
            return Err(crate::error::AnthropicError::invalid_input(
                "This endpoint pages forward only; pass next_page as the after cursor",
            ));
        }
        Ok(())
    }
}

/// Finite traversal ceilings. Reaching a ceiling while more data exists is an error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct PaginationLimits {
    /// Maximum number of HTTP pages. Defaults to 100.
    pub max_pages: usize,
    /// Maximum number of items. Defaults to 10,000.
    pub max_items: usize,
}

impl Default for PaginationLimits {
    fn default() -> Self {
        Self {
            max_pages: 100,
            max_items: 10_000,
        }
    }
}

impl PaginationLimits {
    /// Construct and validate finite, positive traversal limits.
    pub fn new(max_pages: usize, max_items: usize) -> crate::error::Result<Self> {
        let limits = Self {
            max_pages,
            max_items,
        };
        limits.validate()?;
        Ok(limits)
    }

    /// Reject zero limits before requesting any page.
    pub fn validate(&self) -> crate::error::Result<()> {
        if self.max_pages == 0 || self.max_items == 0 {
            return Err(crate::error::AnthropicError::invalid_input(
                "Pagination limits must be positive",
            ));
        }
        Ok(())
    }
}

/// Lazily fetched pages. Polling applies backpressure; dropping cancels in-flight work.
pub struct PageStream<T> {
    inner: std::pin::Pin<Box<dyn futures::Stream<Item = crate::error::Result<Vec<T>>> + Send>>,
}

impl<T> PageStream<T> {
    pub(crate) fn new(
        stream: impl futures::Stream<Item = crate::error::Result<Vec<T>>> + Send + 'static,
    ) -> Self {
        Self {
            inner: Box::pin(stream),
        }
    }

    /// Collect every page, returning an error rather than a truncated vector.
    pub async fn collect_items(mut self) -> crate::error::Result<Vec<T>> {
        use futures::StreamExt;
        let mut items = Vec::new();
        while let Some(page) = self.next().await {
            items.extend(page?);
        }
        Ok(items)
    }
}

impl<T> futures::Stream for PageStream<T> {
    type Item = crate::error::Result<Vec<T>>;

    fn poll_next(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Self::Item>> {
        self.inner.as_mut().poll_next(cx)
    }
}

/// Paginated response wrapper
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PaginatedResponse<T> {
    /// The data items
    pub data: Vec<T>,
    /// Whether there are more items available
    pub has_more: bool,
    /// The cursor for the first item
    pub first_id: Option<String>,
    /// The cursor for the last item
    pub last_id: Option<String>,
}

/// A page from a list endpoint that continues with a token.
///
/// Managed Agents, Dreams, MCP Tunnels, User Profiles and the newer
/// administration endpoints use this shape. Pass `next_page` as
/// [`Pagination::with_after`] to fetch the following page.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(bound(deserialize = "T: Deserialize<'de>"))]
#[non_exhaustive]
pub struct TokenPage<T> {
    /// The items on this page
    pub data: Vec<T>,
    /// Token for the next page; absent or null on the last page
    #[serde(default)]
    pub next_page: Option<String>,
    /// Token for the previous page, on the lists that can be read backwards
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prev_page: Option<String>,
    /// How recent the data is, on analytics reports
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data_refreshed_at: Option<jiff::Timestamp>,
    /// Other page-level fields, kept as received
    #[serde(flatten, default)]
    pub extra: HashMap<String, serde_json::Value>,
}

impl<T> TokenPage<T> {
    /// Create a page, for tests and mock servers.
    pub fn new(data: Vec<T>, next_page: Option<String>) -> Self {
        Self {
            data,
            next_page,
            prev_page: None,
            data_refreshed_at: None,
            extra: HashMap::new(),
        }
    }

    /// Whether another page follows.
    pub fn has_more(&self) -> bool {
        self.next_page.is_some()
    }
}

/// API error response structure
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ApiErrorResponse {
    /// The error type
    #[serde(rename = "type")]
    pub error_type: String,
    /// The error message
    pub message: String,
}

/// File upload progress callback
pub type ProgressCallback = Box<dyn Fn(u64, u64) + Send + Sync>;

/// Model capability flags
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelCapability {
    TextGeneration,
    VisionProcessing,
    FunctionCalling,
    PromptCaching,
    ExtendedThinking,
    LargeContext1M,
    HybridReasoning,
    ToolUseDuringThinking,
}

/// Request priority level
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum RequestPriority {
    Low,
    #[default]
    Normal,
    High,
}

/// Stream event type
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StreamEventType {
    MessageStart,
    MessageDelta,
    MessageStop,
    ContentBlockStart,
    ContentBlockDelta,
    ContentBlockStop,
    Ping,
    Error,
}

impl std::fmt::Display for StreamEventType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MessageStart => write!(f, "message_start"),
            Self::MessageDelta => write!(f, "message_delta"),
            Self::MessageStop => write!(f, "message_stop"),
            Self::ContentBlockStart => write!(f, "content_block_start"),
            Self::ContentBlockDelta => write!(f, "content_block_delta"),
            Self::ContentBlockStop => write!(f, "content_block_stop"),
            Self::Ping => write!(f, "ping"),
            Self::Error => write!(f, "error"),
        }
    }
}

impl std::str::FromStr for StreamEventType {
    type Err = crate::error::AnthropicError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "message_start" => Ok(Self::MessageStart),
            "message_delta" => Ok(Self::MessageDelta),
            "message_stop" => Ok(Self::MessageStop),
            "content_block_start" => Ok(Self::ContentBlockStart),
            "content_block_delta" => Ok(Self::ContentBlockDelta),
            "content_block_stop" => Ok(Self::ContentBlockStop),
            "ping" => Ok(Self::Ping),
            "error" => Ok(Self::Error),
            _ => Err(crate::error::AnthropicError::invalid_input(format!(
                "Unknown stream event type: {}",
                s
            ))),
        }
    }
}
