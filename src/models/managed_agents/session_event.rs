//! What is sent to a session, and what comes back.

mod event;

pub use event::*;

use crate::api::resource::page_params;
use crate::models::common::{ContentBlock, SortOrder};
use crate::models::macros::{open_string_enum, request_struct, response_struct};
use crate::models::managed_agents::agent::AgentSpeed;
use crate::models::managed_agents::session::{
    MonetaryAmount, OutcomeRubric, SendEvent, SessionCacheCreationUsage, SessionServerToolUsage,
    ToolConfirmation,
};
use crate::types::TokenPage;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

open_string_enum! {
    /// What a permission policy decided for a tool call.
    pub enum AgentEvaluatedPermission {
        /// Allow it
        Allow = "allow",
        /// Ask for confirmation
        Ask = "ask",
        /// Deny it
        Deny = "deny",
    }
}

/// What the `auto` policy decided for a tool call.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum AgentAutoEvaluatedPermission {
    /// Allow it
    #[serde(rename = "allow")]
    Allow,
    /// Ask for confirmation
    #[serde(rename = "ask")]
    Ask {
        /// Machine-readable reason for the judgement
        reason_code: String,
    },
    /// Deny it
    #[serde(rename = "deny")]
    Deny {
        /// Machine-readable reason for the judgement
        reason_code: String,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

/// Which policy decided about a tool call.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum AgentToolEvaluation {
    /// Every call runs
    #[serde(rename = "always_allow")]
    AlwaysAllow,
    /// Every call waits for confirmation
    #[serde(rename = "always_ask")]
    AlwaysAsk,
    /// A classifier decides call by call
    #[serde(rename = "auto")]
    Auto {
        /// What the policy decided for this call
        evaluated_permission: AgentAutoEvaluatedPermission,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

/// Whether a session retries by itself after an error.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum RetryStatus {
    /// The session retries by itself
    #[serde(rename = "retrying")]
    Retrying,
    /// The retries are used up and the session waits for input
    #[serde(rename = "exhausted")]
    Exhausted,
    /// The session cannot go on
    #[serde(rename = "terminal")]
    Terminal,
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

response_struct! {
    /// An error during a session. Which fields are set depends on the kind.
    pub struct SessionError {
        required {
            /// Which kind this is
            #[serde(rename = "type")]
            kind: SessionErrorKind,
            /// Readable description
            message: String,
            /// Whether the session retries by itself
            retry_status: RetryStatus,
        }
        optional {
            /// Name of the MCP server, as in the agent's `mcp_servers`
            mcp_server_name: String,
            /// ID of the credential
            credential_id: String,
            /// ID of the vault
            vault_id: String,
            /// URL of the repository
            repository_url: String,
            /// Position of the content block in the event
            content_index: i64,
            /// ID of the event
            event_id: String,
        }
    }
}

open_string_enum! {
    /// Policy category behind a refusal.
    pub enum SessionRefusalStopDetailsCategory {
        /// `cyber`
        Cyber = "cyber",
        /// `bio`
        Bio = "bio",
        /// `frontier_llm`
        FrontierLlm = "frontier_llm",
        /// `reasoning_extraction`
        ReasoningExtraction = "reasoning_extraction",
        /// `general_harms`
        GeneralHarms = "general_harms",
        /// `cryptanalysis`
        Cryptanalysis = "cryptanalysis",
    }
}

response_struct! {
    /// More about a refusal.
    pub struct SessionRefusalStopDetails {
        optional {
            /// Policy category behind the refusal
            category: SessionRefusalStopDetailsCategory,
            /// Readable explanation. The wording can change
            explanation: String,
        }
    }
}

/// Why a session stopped.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum SessionStopReason {
    /// The agent finished its turn
    #[serde(rename = "end_turn")]
    EndTurn,
    /// The agent waits for a tool result or a confirmation
    #[serde(rename = "requires_action")]
    RequiresAction {
        /// IDs of the events that the agent waits on
        event_ids: Vec<String>,
    },
    /// The retries are used up
    #[serde(rename = "retries_exhausted")]
    RetriesExhausted,
    /// `budget_reached`
    #[serde(rename = "budget_reached")]
    BudgetReached,
    /// The model refused
    #[serde(rename = "refusal")]
    Refusal,
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

response_struct! {
    /// Tokens used by one or more model requests.
    pub struct SpanModelUsage {
        required {
            /// Tokens written to the prompt cache
            cache_creation_input_tokens: i64,
            /// Tokens read from the prompt cache
            cache_read_input_tokens: i64,
            /// Uncached input tokens
            input_tokens: i64,
            /// Output tokens
            output_tokens: i64,
        }
        optional {
            /// Inference speed
            speed: AgentSpeed,
        }
    }
}

response_struct! {
    /// What a session has used so far.
    pub struct SessionUsageSnapshot {
        optional {
            /// Seconds spent running
            active_seconds: f64,
            /// Tokens written to the prompt cache, by lifetime
            cache_creation: SessionCacheCreationUsage,
            /// Tokens read from the prompt cache
            cache_read_input_tokens: i64,
            /// Uncached input tokens
            input_tokens: i64,
            /// Cost so far at list price
            list_cost: MonetaryAmount,
            /// Output tokens
            output_tokens: i64,
            /// Tool calls run by the server
            server_tool_use: SessionServerToolUsage,
        }
    }
}

response_struct! {
    /// A phase in the plan of a workflow run.
    pub struct WorkflowRunPhase {
        required {
            /// ID
            id: String,
            /// Name
            name: String,
        }
        optional {
            /// Description
            description: String,
        }
    }
}

response_struct! {
    /// Why a workflow run failed.
    pub struct WorkflowRunError {
        required {
            /// Which kind this is
            #[serde(rename = "type")]
            kind: WorkflowRunErrorKind,
            /// Readable description
            message: String,
        }
    }
}

/// How a workflow run ended.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum WorkflowRunResult {
    /// Finished
    #[serde(rename = "completed")]
    Completed,
    /// An error
    #[serde(rename = "error")]
    Error {
        /// What went wrong
        error: WorkflowRunError,
    },
    /// Stopped
    #[serde(rename = "stopped")]
    Stopped,
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

response_struct! {
    /// The events that were accepted.
    pub struct SendSessionEvents {
        optional {
            /// What to work on
            data: Vec<SessionEvent>,
        }
    }
}

/// The event that a stream is about to deliver in pieces.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum StartEventPreview {
    /// `agent.message`
    #[serde(rename = "agent.message")]
    AgentMessage {
        /// ID
        id: String,
    },
    /// `agent.thinking`
    #[serde(rename = "agent.thinking")]
    AgentThinking {
        /// ID
        id: String,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

response_struct! {
    /// A piece of an event that is still being written.
    pub struct DeltaContent {
        required {
            /// Content
            content: ContentBlock,
        }
        optional {
            /// Position in the previewed event's `content` that the fragment belongs to
            index: i64,
        }
    }
}

open_string_enum! {
    /// Type of a session event.
    pub enum SessionEventType {
        /// `user.message`
        UserMessage = "user.message",
        /// `user.interrupt`
        UserInterrupt = "user.interrupt",
        /// `user.tool_confirmation`
        UserToolConfirmation = "user.tool_confirmation",
        /// `user.custom_tool_result`
        UserCustomToolResult = "user.custom_tool_result",
        /// `agent.custom_tool_use`
        AgentCustomToolUse = "agent.custom_tool_use",
        /// `agent.message`
        AgentMessage = "agent.message",
        /// `agent.thinking`
        AgentThinking = "agent.thinking",
        /// `agent.mcp_tool_use`
        AgentMcpToolUse = "agent.mcp_tool_use",
        /// `agent.mcp_tool_result`
        AgentMcpToolResult = "agent.mcp_tool_result",
        /// `agent.tool_use`
        AgentToolUse = "agent.tool_use",
        /// `agent.tool_result`
        AgentToolResult = "agent.tool_result",
        /// `agent.thread_message_received`
        AgentThreadMessageReceived = "agent.thread_message_received",
        /// `agent.thread_message_sent`
        AgentThreadMessageSent = "agent.thread_message_sent",
        /// `agent.thread_context_compacted`
        AgentThreadContextCompacted = "agent.thread_context_compacted",
        /// `session.error`
        SessionError = "session.error",
        /// `session.status_rescheduled`
        SessionStatusRescheduled = "session.status_rescheduled",
        /// `session.status_running`
        SessionStatusRunning = "session.status_running",
        /// `session.status_idle`
        SessionStatusIdle = "session.status_idle",
        /// `session.status_terminated`
        SessionStatusTerminated = "session.status_terminated",
        /// `session.thread_created`
        SessionThreadCreated = "session.thread_created",
        /// `span.outcome_evaluation_start`
        SpanOutcomeEvaluationStart = "span.outcome_evaluation_start",
        /// `span.outcome_evaluation_end`
        SpanOutcomeEvaluationEnd = "span.outcome_evaluation_end",
        /// `span.model_request_start`
        SpanModelRequestStart = "span.model_request_start",
        /// `span.model_request_end`
        SpanModelRequestEnd = "span.model_request_end",
        /// `span.outcome_evaluation_ongoing`
        SpanOutcomeEvaluationOngoing = "span.outcome_evaluation_ongoing",
        /// `user.define_outcome`
        UserDefineOutcome = "user.define_outcome",
        /// `session.thread_status_running`
        SessionThreadStatusRunning = "session.thread_status_running",
        /// `session.thread_status_idle`
        SessionThreadStatusIdle = "session.thread_status_idle",
        /// `session.thread_status_terminated`
        SessionThreadStatusTerminated = "session.thread_status_terminated",
        /// `user.tool_result`
        UserToolResult = "user.tool_result",
        /// `session.thread_status_rescheduled`
        SessionThreadStatusRescheduled = "session.thread_status_rescheduled",
        /// `session.updated`
        SessionUpdated = "session.updated",
        /// `system.message`
        SystemMessage = "system.message",
        /// `session.usage`
        SessionUsage = "session.usage",
        /// `workflow_run.created`
        WorkflowRunCreated = "workflow_run.created",
        /// `workflow_run.status_running`
        WorkflowRunStatusRunning = "workflow_run.status_running",
        /// `workflow_run.status_idle`
        WorkflowRunStatusIdle = "workflow_run.status_idle",
        /// `workflow_run.status_ended`
        WorkflowRunStatusEnded = "workflow_run.status_ended",
        /// `workflow_run.error`
        WorkflowRunError = "workflow_run.error",
        /// `workflow_run.phase_started`
        WorkflowRunPhaseStarted = "workflow_run.phase_started",
        /// `workflow_run.phase_ended`
        WorkflowRunPhaseEnded = "workflow_run.phase_ended",
    }
}

request_struct! {
    /// Filters and paging for a list of session events.
    pub struct SessionEventListParams {
        optional {
            /// Created after this time
            #[serde(rename = "created_at[gt]")]
            created_at_gt: Timestamp,
            /// Created at or after this time
            #[serde(rename = "created_at[gte]")]
            created_at_gte: Timestamp,
            /// Created before this time
            #[serde(rename = "created_at[lt]")]
            created_at_lt: Timestamp,
            /// Created at or before this time
            #[serde(rename = "created_at[lte]")]
            created_at_lte: Timestamp,
            /// Page size
            limit: u32,
            /// Sort direction
            order: SortOrder,
            /// Token from the previous page's `next_page`
            page: String,
            /// Only events of these types
            types: Vec<SessionEventType>,
        }
    }
}

request_struct! {
    /// Events to send to a session.
    pub struct SessionEventSendRequest {
        required {
            /// Events to send, in order
            events: Vec<SendEvent>,
        }
    }
}

open_string_enum! {
    /// Kind of a session error.
    pub enum SessionErrorKind {
        /// `unknown_error`
        UnknownError = "unknown_error",
        /// `model_overloaded_error`
        ModelOverloadedError = "model_overloaded_error",
        /// `model_rate_limited_error`
        ModelRateLimitedError = "model_rate_limited_error",
        /// `model_request_failed_error`
        ModelRequestFailedError = "model_request_failed_error",
        /// `mcp_connection_failed_error`
        McpConnectionFailedError = "mcp_connection_failed_error",
        /// `mcp_authentication_failed_error`
        McpAuthenticationFailedError = "mcp_authentication_failed_error",
        /// `billing_error`
        BillingError = "billing_error",
        /// `credential_host_unreachable_error`
        CredentialHostUnreachableError = "credential_host_unreachable_error",
        /// `tool_use_limit_reached_error`
        ToolUseLimitReachedError = "tool_use_limit_reached_error",
        /// `compaction_limit_reached_error`
        CompactionLimitReachedError = "compaction_limit_reached_error",
        /// `repository_authentication_error`
        RepositoryAuthenticationError = "repository_authentication_error",
        /// `repository_forbidden_error`
        RepositoryForbiddenError = "repository_forbidden_error",
        /// `repository_not_found_error`
        RepositoryNotFoundError = "repository_not_found_error",
        /// `repository_checkout_error`
        RepositoryCheckoutError = "repository_checkout_error",
        /// `repository_clone_error`
        RepositoryCloneError = "repository_clone_error",
        /// `media_download_failed_error`
        MediaDownloadFailedError = "media_download_failed_error",
        /// `media_processing_failed_error`
        MediaProcessingFailedError = "media_processing_failed_error",
        /// `image_dimensions_too_large_error`
        ImageDimensionsTooLargeError = "image_dimensions_too_large_error",
        /// `file_not_found_error`
        FileNotFoundError = "file_not_found_error",
        /// `media_rejected_error`
        MediaRejectedError = "media_rejected_error",
    }
}

open_string_enum! {
    /// Kind of a workflow run error.
    pub enum WorkflowRunErrorKind {
        /// `timeout_error`
        TimeoutError = "timeout_error",
        /// `program_error`
        ProgramError = "program_error",
        /// `unknown_error`
        UnknownError = "unknown_error",
        /// `thread_limit_error`
        ThreadLimitError = "thread_limit_error",
        /// `max_workflow_runs_error`
        MaxWorkflowRunsError = "max_workflow_runs_error",
    }
}

impl SendEvent {
    /// A text message from the user.
    pub fn user_text(text: impl Into<String>) -> Self {
        Self::UserMessage {
            content: vec![ContentBlock::text(text)],
        }
    }

    /// A request to stop every thread of the session.
    pub fn interrupt() -> Self {
        Self::UserInterrupt {
            session_thread_id: None,
        }
    }

    /// Allow or deny the tool call in an `agent.tool_use`,
    /// `agent.mcp_tool_use` or `agent.custom_tool_use` event.
    pub fn confirm_tool(tool_use_id: impl Into<String>, approve: bool) -> Self {
        Self::UserToolConfirmation {
            result: if approve {
                ToolConfirmation::Allow
            } else {
                ToolConfirmation::Deny
            },
            tool_use_id: tool_use_id.into(),
            deny_message: None,
        }
    }

    /// The result of a custom tool.
    pub fn custom_tool_result(
        custom_tool_use_id: impl Into<String>,
        content: Vec<ContentBlock>,
    ) -> Self {
        Self::UserCustomToolResult {
            custom_tool_use_id: custom_tool_use_id.into(),
            content: Some(content),
            is_error: None,
        }
    }

    /// An outcome to work toward.
    pub fn define_outcome(description: impl Into<String>, rubric: OutcomeRubric) -> Self {
        Self::UserDefineOutcome {
            description: description.into(),
            rubric,
            max_iterations: None,
        }
    }

    /// An instruction with system-prompt authority.
    pub fn system(text: impl Into<String>) -> Self {
        Self::SystemMessage {
            content: vec![ContentBlock::text(text)],
        }
    }
}

impl SessionEvent {
    /// ID of the event. Previews (`event_start`, `event_delta`) and unknown
    /// events have none.
    pub fn id(&self) -> Option<&str> {
        match self {
            Self::UserMessage { id, .. }
            | Self::UserInterrupt { id, .. }
            | Self::UserToolConfirmation { id, .. }
            | Self::UserCustomToolResult { id, .. }
            | Self::AgentCustomToolUse { id, .. }
            | Self::AgentMessage { id, .. }
            | Self::AgentThinking { id, .. }
            | Self::AgentMcpToolUse { id, .. }
            | Self::AgentMcpToolResult { id, .. }
            | Self::AgentToolUse { id, .. }
            | Self::AgentToolResult { id, .. }
            | Self::AgentThreadMessageReceived { id, .. }
            | Self::AgentThreadMessageSent { id, .. }
            | Self::AgentThreadContextCompacted { id, .. }
            | Self::SessionError { id, .. }
            | Self::SessionStatusRescheduled { id, .. }
            | Self::SessionStatusRunning { id, .. }
            | Self::SessionStatusIdle { id, .. }
            | Self::SessionStatusTerminated { id, .. }
            | Self::SessionThreadCreated { id, .. }
            | Self::SpanOutcomeEvaluationStart { id, .. }
            | Self::SpanOutcomeEvaluationEnd { id, .. }
            | Self::SpanModelRequestStart { id, .. }
            | Self::SpanModelRequestEnd { id, .. }
            | Self::SpanOutcomeEvaluationOngoing { id, .. }
            | Self::UserDefineOutcome { id, .. }
            | Self::SessionDeleted { id, .. }
            | Self::SessionThreadStatusRunning { id, .. }
            | Self::SessionThreadStatusIdle { id, .. }
            | Self::SessionThreadStatusTerminated { id, .. }
            | Self::UserToolResult { id, .. }
            | Self::SessionThreadStatusRescheduled { id, .. }
            | Self::SessionUpdated { id, .. }
            | Self::SystemMessage { id, .. }
            | Self::SessionUsage { id, .. }
            | Self::WorkflowRunCreated { id, .. }
            | Self::WorkflowRunStatusEnded { id, .. }
            | Self::WorkflowRunPhaseStarted { id, .. }
            | Self::WorkflowRunPhaseEnded { id, .. }
            | Self::WorkflowRunStatusRunning { id, .. }
            | Self::WorkflowRunStatusIdle { id, .. }
            | Self::WorkflowRunError { id, .. } => Some(id),
            _ => None,
        }
    }
}

/// A page of session events.
pub type SessionEventListResponse = TokenPage<SessionEvent>;

page_params!(SessionEventListParams; optional SessionEventListParams);
