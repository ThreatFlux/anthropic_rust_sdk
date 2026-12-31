//! The events of a session.

use crate::models::common::ContentBlock;
use crate::models::macros::open_tagged_enum;
use crate::models::managed_agents::session::{
    BudgetLimit, OutcomeRubric, SessionAgent, ToolConfirmation,
};
use crate::models::managed_agents::session_event::{
    AgentEvaluatedPermission, AgentToolEvaluation, DeltaContent, SessionError,
    SessionRefusalStopDetails, SessionStopReason, SessionUsageSnapshot, SpanModelUsage,
    StartEventPreview, WorkflowRunError, WorkflowRunPhase, WorkflowRunResult,
};
use jiff::Timestamp;
use serde_json::Value;
use std::collections::HashMap;

open_tagged_enum! {
    /// Something that happened in a session.
    #[derive(Debug, Clone, PartialEq)]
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
    }
}
