//! What is sent to a session, and what comes back.

use super::agent::AgentSpeed;
use super::session::{
    BudgetLimit, MonetaryAmount, OutcomeRubric, SendEvent, SessionAgent, SessionCacheCreationUsage,
    SessionServerToolUsage, ToolConfirmation,
};
use crate::api::resource::page_params;
use crate::models::common::ContentBlock;
use crate::models::common::SortOrder;
use crate::models::macros::{open_string_enum, request_struct, response_struct};
use crate::types::TokenPage;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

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

/// Something that happened in a session.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum SessionEvent {
    /// A message from the user
    #[serde(rename = "user.message")]
    UserMessage {
        /// ID
        id: String,
        /// Content
        content: Vec<ContentBlock>,
        /// When the event was processed. `None` while it is queued
        #[serde(default, skip_serializing_if = "Option::is_none")]
        processed_at: Option<Timestamp>,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// A request to stop the current turn
    #[serde(rename = "user.interrupt")]
    UserInterrupt {
        /// ID
        id: String,
        /// When the event was processed. `None` while it is queued
        #[serde(default, skip_serializing_if = "Option::is_none")]
        processed_at: Option<Timestamp>,
        /// ID of the session thread
        #[serde(default, skip_serializing_if = "Option::is_none")]
        session_thread_id: Option<String>,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// An answer to a tool call that waited for confirmation
    #[serde(rename = "user.tool_confirmation")]
    UserToolConfirmation {
        /// ID
        id: String,
        /// Outcome
        result: ToolConfirmation,
        /// ID of the tool-use event that this answers
        tool_use_id: String,
        /// Reason for a denial, shown to the agent
        #[serde(default, skip_serializing_if = "Option::is_none")]
        deny_message: Option<String>,
        /// When the event was processed. `None` while it is queued
        #[serde(default, skip_serializing_if = "Option::is_none")]
        processed_at: Option<Timestamp>,
        /// ID of the session thread
        #[serde(default, skip_serializing_if = "Option::is_none")]
        session_thread_id: Option<String>,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// The result of a custom tool
    #[serde(rename = "user.custom_tool_result")]
    UserCustomToolResult {
        /// ID
        id: String,
        /// ID of the `agent.custom_tool_use` event that this answers
        custom_tool_use_id: String,
        /// Content
        #[serde(default, skip_serializing_if = "Option::is_none")]
        content: Option<Vec<ContentBlock>>,
        /// Whether the tool failed
        #[serde(default, skip_serializing_if = "Option::is_none")]
        is_error: Option<bool>,
        /// When the event was processed. `None` while it is queued
        #[serde(default, skip_serializing_if = "Option::is_none")]
        processed_at: Option<Timestamp>,
        /// ID of the session thread
        #[serde(default, skip_serializing_if = "Option::is_none")]
        session_thread_id: Option<String>,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// A custom tool call for your code to run
    #[serde(rename = "agent.custom_tool_use")]
    AgentCustomToolUse {
        /// ID
        id: String,
        /// Input of the tool call
        input: HashMap<String, Value>,
        /// Name
        name: String,
        /// When the event was processed. `None` while it is queued
        processed_at: Timestamp,
        /// What the policy decided for this call
        #[serde(default, skip_serializing_if = "Option::is_none")]
        evaluated_permission: Option<AgentEvaluatedPermission>,
        /// Which policy decided, and how
        #[serde(default, skip_serializing_if = "Option::is_none")]
        evaluation: Option<AgentToolEvaluation>,
        /// ID of the session thread
        #[serde(default, skip_serializing_if = "Option::is_none")]
        session_thread_id: Option<String>,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// Text from the agent
    #[serde(rename = "agent.message")]
    AgentMessage {
        /// ID
        id: String,
        /// Content
        content: Vec<ContentBlock>,
        /// When the event was processed. `None` while it is queued
        processed_at: Timestamp,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// The agent is thinking
    #[serde(rename = "agent.thinking")]
    AgentThinking {
        /// ID
        id: String,
        /// When the event was processed. `None` while it is queued
        processed_at: Timestamp,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// A call to an MCP tool
    #[serde(rename = "agent.mcp_tool_use")]
    AgentMcpToolUse {
        /// ID
        id: String,
        /// Input of the tool call
        input: HashMap<String, Value>,
        /// Name of the MCP server, as in the agent's `mcp_servers`
        mcp_server_name: String,
        /// Name
        name: String,
        /// When the event was processed. `None` while it is queued
        processed_at: Timestamp,
        /// What the policy decided for this call
        #[serde(default, skip_serializing_if = "Option::is_none")]
        evaluated_permission: Option<AgentEvaluatedPermission>,
        /// Which policy decided, and how
        #[serde(default, skip_serializing_if = "Option::is_none")]
        evaluation: Option<AgentToolEvaluation>,
        /// ID of the session thread
        #[serde(default, skip_serializing_if = "Option::is_none")]
        session_thread_id: Option<String>,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// The result of an MCP tool
    #[serde(rename = "agent.mcp_tool_result")]
    AgentMcpToolResult {
        /// ID
        id: String,
        /// ID of the `agent.mcp_tool_use` event that this answers
        mcp_tool_use_id: String,
        /// When the event was processed. `None` while it is queued
        processed_at: Timestamp,
        /// Content
        #[serde(default, skip_serializing_if = "Option::is_none")]
        content: Option<Vec<ContentBlock>>,
        /// Whether the tool failed
        #[serde(default, skip_serializing_if = "Option::is_none")]
        is_error: Option<bool>,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// A call to a built-in tool
    #[serde(rename = "agent.tool_use")]
    AgentToolUse {
        /// ID
        id: String,
        /// Input of the tool call
        input: HashMap<String, Value>,
        /// Name
        name: String,
        /// When the event was processed. `None` while it is queued
        processed_at: Timestamp,
        /// What the policy decided for this call
        #[serde(default, skip_serializing_if = "Option::is_none")]
        evaluated_permission: Option<AgentEvaluatedPermission>,
        /// Which policy decided, and how
        #[serde(default, skip_serializing_if = "Option::is_none")]
        evaluation: Option<AgentToolEvaluation>,
        /// ID of the session thread
        #[serde(default, skip_serializing_if = "Option::is_none")]
        session_thread_id: Option<String>,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// The result of a built-in tool
    #[serde(rename = "agent.tool_result")]
    AgentToolResult {
        /// ID
        id: String,
        /// When the event was processed. `None` while it is queued
        processed_at: Timestamp,
        /// ID of the tool-use event that this answers
        tool_use_id: String,
        /// Content
        #[serde(default, skip_serializing_if = "Option::is_none")]
        content: Option<Vec<ContentBlock>>,
        /// Whether the tool failed
        #[serde(default, skip_serializing_if = "Option::is_none")]
        is_error: Option<bool>,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// A message that a thread received from another
    #[serde(rename = "agent.thread_message_received")]
    AgentThreadMessageReceived {
        /// ID
        id: String,
        /// Content
        content: Vec<ContentBlock>,
        /// ID of the thread that sent the message
        from_session_thread_id: String,
        /// When the event was processed. `None` while it is queued
        processed_at: Timestamp,
        /// Name of the agent that sent it. Absent for the primary agent
        #[serde(default, skip_serializing_if = "Option::is_none")]
        from_agent_name: Option<String>,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// A message that a thread sent to another
    #[serde(rename = "agent.thread_message_sent")]
    AgentThreadMessageSent {
        /// ID
        id: String,
        /// Content
        content: Vec<ContentBlock>,
        /// When the event was processed. `None` while it is queued
        processed_at: Timestamp,
        /// ID of the thread that receives the message
        to_session_thread_id: String,
        /// Name of the agent that receives it. Absent for the primary agent
        #[serde(default, skip_serializing_if = "Option::is_none")]
        to_agent_name: Option<String>,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// Earlier context was summarized
    #[serde(rename = "agent.thread_context_compacted")]
    AgentThreadContextCompacted {
        /// ID
        id: String,
        /// When the event was processed. `None` while it is queued
        processed_at: Timestamp,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// Something went wrong
    #[serde(rename = "session.error")]
    SessionError {
        /// ID
        id: String,
        /// What went wrong
        error: SessionError,
        /// When the event was processed. `None` while it is queued
        processed_at: Timestamp,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// The session retries after an error
    #[serde(rename = "session.status_rescheduled")]
    SessionStatusRescheduled {
        /// ID
        id: String,
        /// When the event was processed. `None` while it is queued
        processed_at: Timestamp,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// The session is working
    #[serde(rename = "session.status_running")]
    SessionStatusRunning {
        /// ID
        id: String,
        /// When the event was processed. `None` while it is queued
        processed_at: Timestamp,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// The session waits for input
    #[serde(rename = "session.status_idle")]
    SessionStatusIdle {
        /// ID
        id: String,
        /// When the event was processed. `None` while it is queued
        processed_at: Timestamp,
        /// More about why the session stopped
        #[serde(default, skip_serializing_if = "Option::is_none")]
        stop_details: Option<SessionRefusalStopDetails>,
        /// Why the session stopped
        stop_reason: SessionStopReason,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// The session has ended
    #[serde(rename = "session.status_terminated")]
    SessionStatusTerminated {
        /// ID
        id: String,
        /// When the event was processed. `None` while it is queued
        processed_at: Timestamp,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// A thread was started
    #[serde(rename = "session.thread_created")]
    SessionThreadCreated {
        /// ID
        id: String,
        /// Name of the agent that the thread runs
        agent_name: String,
        /// When the event was processed. `None` while it is queued
        processed_at: Timestamp,
        /// ID of the session thread
        session_thread_id: String,
        /// ID of the workflow run, when one is involved
        #[serde(default, skip_serializing_if = "Option::is_none")]
        workflow_run_id: Option<String>,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// An evaluation of an outcome started
    #[serde(rename = "span.outcome_evaluation_start")]
    SpanOutcomeEvaluationStart {
        /// ID
        id: String,
        /// Which revision this is, starting at 0
        iteration: i64,
        /// ID of the outcome
        outcome_id: String,
        /// When the event was processed. `None` while it is queued
        processed_at: Timestamp,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// An evaluation of an outcome ended
    #[serde(rename = "span.outcome_evaluation_end")]
    SpanOutcomeEvaluationEnd {
        /// ID
        id: String,
        /// Readable explanation. The wording can change
        explanation: String,
        /// Which revision this is, starting at 0
        iteration: i64,
        /// ID of the event that opened this evaluation
        outcome_evaluation_start_id: String,
        /// ID of the outcome
        outcome_id: String,
        /// When the event was processed. `None` while it is queued
        processed_at: Timestamp,
        /// Outcome
        result: String,
        /// Tokens used
        usage: SpanModelUsage,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// A model request started
    #[serde(rename = "span.model_request_start")]
    SpanModelRequestStart {
        /// ID
        id: String,
        /// When the event was processed. `None` while it is queued
        processed_at: Timestamp,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// A model request ended
    #[serde(rename = "span.model_request_end")]
    SpanModelRequestEnd {
        /// ID
        id: String,
        /// Whether the tool failed
        #[serde(default, skip_serializing_if = "Option::is_none")]
        is_error: Option<bool>,
        /// ID of the event that opened this model request
        model_request_start_id: String,
        /// Tokens used by the model request
        model_usage: SpanModelUsage,
        /// When the event was processed. `None` while it is queued
        processed_at: Timestamp,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// An evaluation of an outcome is still going on
    #[serde(rename = "span.outcome_evaluation_ongoing")]
    SpanOutcomeEvaluationOngoing {
        /// ID
        id: String,
        /// Which revision this is, starting at 0
        iteration: i64,
        /// ID of the outcome
        outcome_id: String,
        /// When the event was processed. `None` while it is queued
        processed_at: Timestamp,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// An outcome to work toward
    #[serde(rename = "user.define_outcome")]
    UserDefineOutcome {
        /// ID
        id: String,
        /// Description
        description: String,
        /// How many times to evaluate and revise before giving up
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max_iterations: Option<i64>,
        /// ID of the outcome
        outcome_id: String,
        /// When the event was processed. `None` while it is queued
        processed_at: Timestamp,
        /// How to grade the outcome
        rubric: OutcomeRubric,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// The session was deleted
    #[serde(rename = "session.deleted")]
    SessionDeleted {
        /// ID
        id: String,
        /// When the event was processed. `None` while it is queued
        processed_at: Timestamp,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// A thread is working
    #[serde(rename = "session.thread_status_running")]
    SessionThreadStatusRunning {
        /// ID
        id: String,
        /// Name of the agent that the thread runs
        agent_name: String,
        /// When the event was processed. `None` while it is queued
        processed_at: Timestamp,
        /// ID of the session thread
        session_thread_id: String,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// A thread waits for input
    #[serde(rename = "session.thread_status_idle")]
    SessionThreadStatusIdle {
        /// ID
        id: String,
        /// Name of the agent that the thread runs
        agent_name: String,
        /// When the event was processed. `None` while it is queued
        processed_at: Timestamp,
        /// ID of the session thread
        session_thread_id: String,
        /// More about why the session stopped
        #[serde(default, skip_serializing_if = "Option::is_none")]
        stop_details: Option<SessionRefusalStopDetails>,
        /// Why the session stopped
        stop_reason: SessionStopReason,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// A thread has ended
    #[serde(rename = "session.thread_status_terminated")]
    SessionThreadStatusTerminated {
        /// ID
        id: String,
        /// Name of the agent that the thread runs
        agent_name: String,
        /// When the event was processed. `None` while it is queued
        processed_at: Timestamp,
        /// ID of the session thread
        session_thread_id: String,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// The result of a built-in tool that your worker ran
    #[serde(rename = "user.tool_result")]
    UserToolResult {
        /// ID
        id: String,
        /// ID of the tool-use event that this answers
        tool_use_id: String,
        /// Content
        #[serde(default, skip_serializing_if = "Option::is_none")]
        content: Option<Vec<ContentBlock>>,
        /// Whether the tool failed
        #[serde(default, skip_serializing_if = "Option::is_none")]
        is_error: Option<bool>,
        /// When the event was processed. `None` while it is queued
        #[serde(default, skip_serializing_if = "Option::is_none")]
        processed_at: Option<Timestamp>,
        /// ID of the session thread
        #[serde(default, skip_serializing_if = "Option::is_none")]
        session_thread_id: Option<String>,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// A thread retries after an error
    #[serde(rename = "session.thread_status_rescheduled")]
    SessionThreadStatusRescheduled {
        /// ID
        id: String,
        /// Name of the agent that the thread runs
        agent_name: String,
        /// When the event was processed. `None` while it is queued
        processed_at: Timestamp,
        /// ID of the session thread
        session_thread_id: String,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// The session's settings changed
    #[serde(rename = "session.updated")]
    SessionUpdated {
        /// ID
        id: String,
        /// When the event was processed. `None` while it is queued
        processed_at: Timestamp,
        /// The agent and the version of it to run
        #[serde(default, skip_serializing_if = "Option::is_none")]
        agent: Option<Box<SessionAgent>>,
        /// Spending limit. `None` means no limit
        #[serde(default, skip_serializing_if = "Option::is_none")]
        budget: Option<BudgetLimit>,
        /// Your own key-value pairs
        #[serde(default, skip_serializing_if = "Option::is_none")]
        metadata: Option<HashMap<String, String>>,
        /// Title
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// An instruction with system-prompt authority
    #[serde(rename = "system.message")]
    SystemMessage {
        /// ID
        id: String,
        /// Content
        content: Vec<ContentBlock>,
        /// When the event was processed. `None` while it is queued
        #[serde(default, skip_serializing_if = "Option::is_none")]
        processed_at: Option<Timestamp>,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// What the session has used so far
    #[serde(rename = "session.usage")]
    SessionUsage {
        /// ID
        id: String,
        /// When the event was processed. `None` while it is queued
        processed_at: Timestamp,
        /// Tokens used
        usage: SessionUsageSnapshot,
        /// Spending limit. `None` means no limit
        #[serde(default, skip_serializing_if = "Option::is_none")]
        budget: Option<BudgetLimit>,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// A workflow run was started
    #[serde(rename = "workflow_run.created")]
    WorkflowRunCreated {
        /// ID
        id: String,
        /// Description
        #[serde(default, skip_serializing_if = "Option::is_none")]
        description: Option<String>,
        /// Name
        name: String,
        /// The planned phases, in order
        phases: Vec<WorkflowRunPhase>,
        /// When the event was processed. `None` while it is queued
        processed_at: Timestamp,
        /// ID of the workflow run, when one is involved
        workflow_run_id: String,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// A workflow run ended
    #[serde(rename = "workflow_run.status_ended")]
    WorkflowRunStatusEnded {
        /// ID
        id: String,
        /// When the event was processed. `None` while it is queued
        processed_at: Timestamp,
        /// Outcome
        result: WorkflowRunResult,
        /// ID of the workflow run, when one is involved
        workflow_run_id: String,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// A phase of a workflow run started
    #[serde(rename = "workflow_run.phase_started")]
    WorkflowRunPhaseStarted {
        /// ID
        id: String,
        /// When the event was processed. `None` while it is queued
        processed_at: Timestamp,
        /// ID of the workflow run, when one is involved
        workflow_run_id: String,
        /// ID of the phase
        workflow_run_phase_id: String,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// A phase of a workflow run ended
    #[serde(rename = "workflow_run.phase_ended")]
    WorkflowRunPhaseEnded {
        /// ID
        id: String,
        /// ID of the event that opened the phase
        phase_started_id: String,
        /// When the event was processed. `None` while it is queued
        processed_at: Timestamp,
        /// ID of the workflow run, when one is involved
        workflow_run_id: String,
        /// ID of the phase
        workflow_run_phase_id: String,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// A workflow run is working
    #[serde(rename = "workflow_run.status_running")]
    WorkflowRunStatusRunning {
        /// ID
        id: String,
        /// When the event was processed. `None` while it is queued
        processed_at: Timestamp,
        /// ID of the workflow run, when one is involved
        workflow_run_id: String,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// A workflow run waits
    #[serde(rename = "workflow_run.status_idle")]
    WorkflowRunStatusIdle {
        /// ID
        id: String,
        /// When the event was processed. `None` while it is queued
        processed_at: Timestamp,
        /// ID of the workflow run, when one is involved
        workflow_run_id: String,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// Something went wrong in a workflow run
    #[serde(rename = "workflow_run.error")]
    WorkflowRunError {
        /// ID
        id: String,
        /// What went wrong
        error: WorkflowRunError,
        /// When the event was processed. `None` while it is queued
        processed_at: Timestamp,
        /// ID of the workflow run, when one is involved
        #[serde(default, skip_serializing_if = "Option::is_none")]
        workflow_run_id: Option<String>,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// An event is about to arrive in pieces
    #[serde(rename = "event_start")]
    EventStart {
        /// Type and ID of the event being previewed
        event: StartEventPreview,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
    /// A piece of an event
    #[serde(rename = "event_delta")]
    EventDelta {
        /// The next fragment of the previewed event
        delta: DeltaContent,
        /// ID of the event
        event_id: String,
        /// Fields this SDK does not model
        #[serde(flatten, default)]
        extra: HashMap<String, Value>,
    },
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
