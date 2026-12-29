//! Sessions, their resources and their threads.

use super::agent::{
    Agent, AgentModel, AgentSkill, AgentTool, ExecutionIdentity, McpServer, MultiagentAdvisor,
    MultiagentInlineAgents,
};
use crate::api::resource::page_params;
use crate::models::common::ContentBlock;
use crate::models::macros::{open_string_enum, request_struct, response_struct};
use crate::models::secret::SecretString;
use crate::types::TokenPage;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

open_string_enum! {
    /// Whether a tool call may run.
    pub enum ToolConfirmation {
        /// Allow it
        Allow = "allow",
        /// Deny it
        Deny = "deny",
    }
}

/// How to grade an outcome.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum OutcomeRubric {
    /// A file
    #[serde(rename = "file")]
    File {
        /// ID of the file
        file_id: String,
    },
    /// Text
    #[serde(rename = "text")]
    Text {
        /// Content
        content: String,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

response_struct! {
    /// An agent as a session thread runs it.
    pub struct SessionThreadAgent {
        required {
            /// ID
            id: String,
            /// Identity that runs act as
            execution_identity: ExecutionIdentity,
            /// MCP servers that the agent can use
            mcp_servers: Vec<McpServer>,
            /// Model ID
            model: AgentModel,
            /// Name
            name: String,
            /// Skills that the agent can use
            skills: Vec<AgentSkill>,
            /// Tools that the agent can use
            tools: Vec<AgentTool>,
            /// Version number
            version: i64,
        }
        optional {
            /// Description
            description: String,
            /// System prompt
            system: String,
        }
    }
}

/// An agent that a session's coordinator may start.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum SessionMultiagentCoordinatorAgent {
    /// A saved agent
    #[serde(rename = "agent")]
    Agent(Box<SessionThreadAgent>),
    /// A model to consult, which runs no tools
    #[serde(rename = "advisor")]
    Advisor {
        /// Model ID
        model: String,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

/// Whether a session can start threads.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum SessionMultiagentSubagents {
    /// Switched on
    #[serde(rename = "enabled")]
    Enabled {
        /// Whether the agent may define unsaved agents when it starts session threads
        inline_agents: MultiagentInlineAgents,
        /// Saved agents that this agent may start as session threads
        predefined_agents: Vec<SessionThreadAgent>,
    },
    /// Switched off
    #[serde(rename = "disabled")]
    Disabled,
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

/// Whether a session can start workflow runs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum SessionMultiagentWorkflows {
    /// Switched on
    #[serde(rename = "enabled")]
    Enabled {
        /// Whether the agent may define unsaved agents when it starts session threads
        inline_agents: MultiagentInlineAgents,
        /// Saved agents that this agent may start as session threads
        predefined_agents: Vec<SessionThreadAgent>,
    },
    /// Switched off
    #[serde(rename = "disabled")]
    Disabled,
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

/// How a session's agent works with other agents.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum SessionMultiagent {
    /// A coordinator with a list of agents
    #[serde(rename = "coordinator")]
    Coordinator {
        /// Agents that the coordinator may start as session threads
        agents: Vec<SessionMultiagentCoordinatorAgent>,
    },
    /// Advisor, session threads and workflow runs, each switched on separately
    #[serde(rename = "multiagent_20261001")]
    Multiagent {
        /// Whether the primary thread can consult an advisor model
        advisor: MultiagentAdvisor,
        /// Whether the agent can start session threads
        subagents: SessionMultiagentSubagents,
        /// Whether the agent can start workflow runs
        workflows: SessionMultiagentWorkflows,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

response_struct! {
    /// The agent as a session runs it.
    pub struct SessionAgent {
        required {
            /// ID
            id: String,
            /// Identity that runs act as
            execution_identity: ExecutionIdentity,
            /// MCP servers that the agent can use
            mcp_servers: Vec<McpServer>,
            /// Model ID
            model: AgentModel,
            /// Name
            name: String,
            /// Skills that the agent can use
            skills: Vec<AgentSkill>,
            /// Tools that the agent can use
            tools: Vec<AgentTool>,
            /// Version number
            version: i64,
        }
        optional {
            /// Description
            description: String,
            /// How the agent works with other agents
            multiagent: SessionMultiagent,
            /// System prompt
            system: String,
        }
    }
}

open_string_enum! {
    /// Currency of an amount.
    pub enum Currency {
        /// `USD`
        USD = "USD",
    }
}

request_struct! {
    /// An amount of money.
    pub struct MonetaryAmount {
        required {
            /// Amount in minor units, as a decimal string: `"2500"` is 25.00 USD
            amount: String,
            /// Currency of the amount
            currency: Currency,
        }
    }
}

request_struct! {
    /// Spending limit of a session.
    pub struct BudgetLimit {
        type "limit";
        required {
            /// Most that the session may cost at list price
            max_list_cost: MonetaryAmount,
        }
    }
}

response_struct! {
    /// Tokens written to the prompt cache, by lifetime.
    pub struct SessionCacheCreationUsage {
        optional {
            /// Tokens written with a one-hour lifetime
            ephemeral_1h_input_tokens: i64,
            /// Tokens written with a five-minute lifetime
            ephemeral_5m_input_tokens: i64,
        }
    }
}

response_struct! {
    /// Tool calls run by the server.
    pub struct SessionServerToolUsage {
        optional {
            /// Web fetches run by the server
            web_fetch_requests: i64,
            /// Web searches run by the server
            web_search_requests: i64,
        }
    }
}

/// What to check out of a repository.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum RepositoryCheckout {
    /// A branch
    #[serde(rename = "branch")]
    Branch {
        /// Name
        name: String,
    },
    /// A single commit
    #[serde(rename = "commit")]
    Commit {
        /// Commit to check out, as a full SHA
        sha: String,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

response_struct! {
    /// A GitHub repository in a session's container.
    pub struct GithubRepositoryResource {
        required {
            /// ID
            id: String,
            /// When it was created
            created_at: Timestamp,
            /// Where it appears in the container
            mount_path: String,
            /// When it was last changed
            updated_at: Timestamp,
            /// URL
            url: String,
        }
        optional {
            /// Branch or commit to check out. The default branch when unset
            checkout: RepositoryCheckout,
        }
    }
}

response_struct! {
    /// A file in a session's container.
    pub struct FileResource {
        required {
            /// ID
            id: String,
            /// When it was created
            created_at: Timestamp,
            /// ID of the file
            file_id: String,
            /// Where it appears in the container
            mount_path: String,
            /// When it was last changed
            updated_at: Timestamp,
        }
    }
}

open_string_enum! {
    /// What a session may do with a memory store.
    pub enum MemoryStoreAccess {
        /// Reading and writing
        ReadWrite = "read_write",
        /// Reading only
        ReadOnly = "read_only",
    }
}

request_struct! {
    /// A memory store in a session's container.
    pub struct MemoryStoreResource {
        required {
            /// ID of the memory store
            memory_store_id: String,
        }
        optional {
            /// Whether the agent may write to the store
            access: MemoryStoreAccess,
            /// Description
            description: String,
            /// How the agent should use the store in this session
            instructions: String,
            /// Where it appears in the container
            mount_path: String,
            /// Name
            name: String,
        }
    }
}

/// A file, repository or memory store in a session's container.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum SessionResource {
    /// A GitHub repository
    #[serde(rename = "github_repository")]
    GithubRepository(GithubRepositoryResource),
    /// A file
    #[serde(rename = "file")]
    File(FileResource),
    /// A memory store
    #[serde(rename = "memory_store")]
    MemoryStore(MemoryStoreResource),
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

response_struct! {
    /// Confirms that a session resource was deleted.
    pub struct DeletedSessionResource {
        required {
            /// ID
            id: String,
            /// ID of the session resource
            session_resource_id: String,
        }
    }
}

/// Whether an agent keeps working while its tools run.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum SessionAsyncTools {
    /// Switched on
    #[serde(rename = "enabled")]
    Enabled,
    /// Switched off
    #[serde(rename = "disabled")]
    Disabled,
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

response_struct! {
    /// State of one outcome given to a session.
    pub struct OutcomeEvaluation {
        required {
            /// Description
            description: String,
            /// Which revision this is, starting at 0
            iteration: i64,
            /// ID of the outcome
            outcome_id: String,
            /// Outcome
            result: String,
        }
        optional {
            /// When the outcome was settled
            completed_at: Timestamp,
            /// Readable explanation. The wording can change
            explanation: String,
        }
    }
}

response_struct! {
    /// How long a session has existed and run.
    pub struct SessionStats {
        optional {
            /// Seconds spent running
            active_seconds: f64,
            /// Seconds since creation, up to the end if it has ended
            duration_seconds: f64,
        }
    }
}

open_string_enum! {
    /// Status of a session.
    pub enum SessionStatus {
        /// Retrying after an error
        Rescheduling = "rescheduling",
        /// Working
        Running = "running",
        /// Waiting for input
        Idle = "idle",
        /// Ended
        Terminated = "terminated",
    }
}

response_struct! {
    /// What a session has used in total.
    pub struct SessionUsage {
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
    /// A run of an agent in an environment.
    pub struct Session {
        required {
            /// ID
            id: String,
            /// The agent and the version of it to run
            agent: SessionAgent,
            /// Whether the agent keeps working while its tools run
            async_tools: SessionAsyncTools,
            /// When it was created
            created_at: Timestamp,
            /// ID of the environment
            environment_id: String,
            /// Your own key-value pairs
            metadata: HashMap<String, String>,
            /// State of each outcome given to the session
            outcome_evaluations: Vec<OutcomeEvaluation>,
            /// Files, repositories and memory stores available in the container
            resources: Vec<SessionResource>,
            /// How long it has existed and run
            stats: SessionStats,
            /// Current status
            status: SessionStatus,
            /// When it was last changed
            updated_at: Timestamp,
            /// Tokens used
            usage: SessionUsage,
            /// IDs of the vaults whose credentials the session can use
            vault_ids: Vec<String>,
        }
        optional {
            /// When it was archived, or `None`
            archived_at: Timestamp,
            /// Spending limit. `None` means no limit
            budget: BudgetLimit,
            /// Title
            title: String,
            /// ID of the deployment
            deployment_id: String,
        }
    }
}

response_struct! {
    /// Confirms that a session was deleted.
    pub struct DeletedSession {
        required {
            /// ID
            id: String,
        }
    }
}

response_struct! {
    /// An agent that was defined while a session ran.
    pub struct InlineAgent {
        required {
            /// Identity that runs act as
            execution_identity: ExecutionIdentity,
            /// MCP servers that the agent can use
            mcp_servers: Vec<McpServer>,
            /// Model ID
            model: AgentModel,
            /// Name
            name: String,
            /// Skills that the agent can use
            skills: Vec<AgentSkill>,
            /// Tools that the agent can use
            tools: Vec<AgentTool>,
        }
        optional {
            /// Description
            description: String,
            /// System prompt
            system: String,
        }
    }
}

/// Which agent a thread runs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum ThreadAgent {
    /// A saved agent
    #[serde(rename = "agent")]
    Agent(SessionThreadAgent),
    /// A model to consult, which runs no tools
    #[serde(rename = "advisor")]
    Advisor {
        /// Model ID
        model: String,
    },
    /// An agent that was defined while a session ran.
    #[serde(rename = "inline")]
    Inline(InlineAgent),
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

response_struct! {
    /// How long a thread has existed and run.
    pub struct SessionThreadStats {
        optional {
            /// Seconds spent running
            active_seconds: f64,
            /// Seconds since creation, up to the end if it has ended
            duration_seconds: f64,
            /// Seconds before the thread began to run
            startup_seconds: f64,
        }
    }
}

open_string_enum! {
    /// Status of a session thread.
    pub enum SessionThreadStatus {
        /// Working
        Running = "running",
        /// Waiting for input
        Idle = "idle",
        /// Retrying after an error
        Rescheduling = "rescheduling",
        /// Ended
        Terminated = "terminated",
    }
}

response_struct! {
    /// What a session thread has used.
    pub struct SessionThreadUsage {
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
    /// One line of work in a session, with its own context.
    pub struct SessionThread {
        required {
            /// ID
            id: String,
            /// The agent and the version of it to run
            agent: ThreadAgent,
            /// When it was created
            created_at: Timestamp,
            /// ID of the session
            session_id: String,
            /// Current status
            status: SessionThreadStatus,
            /// When it was last changed
            updated_at: Timestamp,
        }
        optional {
            /// When it was archived, or `None`
            archived_at: Timestamp,
            /// ID of the thread that started this one. `None` for the primary thread
            parent_thread_id: String,
            /// How long it has existed and run
            stats: SessionThreadStats,
            /// Tokens used
            usage: SessionThreadUsage,
            /// ID of the workflow run, when one is involved
            workflow_run_id: String,
        }
    }
}

open_string_enum! {
    /// Sort direction.
    pub enum SortOrder {
        /// Oldest first
        Asc = "asc",
        /// Newest first
        Desc = "desc",
    }
}

/// An event to send to a session.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum SendEvent {
    /// A message from the user
    #[serde(rename = "user.message")]
    UserMessage {
        /// Content
        content: Vec<ContentBlock>,
    },
    /// A request to stop the current turn
    #[serde(rename = "user.interrupt")]
    UserInterrupt {
        /// ID of the session thread
        #[serde(default, skip_serializing_if = "Option::is_none")]
        session_thread_id: Option<String>,
    },
    /// An answer to a tool call that waited for confirmation
    #[serde(rename = "user.tool_confirmation")]
    UserToolConfirmation {
        /// Outcome
        result: ToolConfirmation,
        /// ID of the tool-use event that this answers
        tool_use_id: String,
        /// Reason for a denial, shown to the agent
        #[serde(default, skip_serializing_if = "Option::is_none")]
        deny_message: Option<String>,
    },
    /// The result of a custom tool
    #[serde(rename = "user.custom_tool_result")]
    UserCustomToolResult {
        /// ID of the `agent.custom_tool_use` event that this answers
        custom_tool_use_id: String,
        /// Content
        #[serde(default, skip_serializing_if = "Option::is_none")]
        content: Option<Vec<ContentBlock>>,
        /// Whether the tool failed
        #[serde(default, skip_serializing_if = "Option::is_none")]
        is_error: Option<bool>,
    },
    /// An outcome to work toward
    #[serde(rename = "user.define_outcome")]
    UserDefineOutcome {
        /// Description
        description: String,
        /// How to grade the outcome
        rubric: OutcomeRubric,
        /// How many times to evaluate and revise before giving up
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max_iterations: Option<i64>,
    },
    /// The result of a built-in tool that your worker ran
    #[serde(rename = "user.tool_result")]
    UserToolResult {
        /// ID of the tool-use event that this answers
        tool_use_id: String,
        /// Content
        #[serde(default, skip_serializing_if = "Option::is_none")]
        content: Option<Vec<ContentBlock>>,
        /// Whether the tool failed
        #[serde(default, skip_serializing_if = "Option::is_none")]
        is_error: Option<bool>,
    },
    /// An instruction with system-prompt authority
    #[serde(rename = "system.message")]
    SystemMessage {
        /// Content
        content: Vec<ContentBlock>,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

open_string_enum! {
    /// An event that can be streamed piece by piece.
    pub enum EventDeltaType {
        /// `agent.message`
        AgentMessage = "agent.message",
        /// `agent.thinking`
        AgentThinking = "agent.thinking",
    }
}

request_struct! {
    /// A saved agent with some settings replaced for one session.
    pub struct AgentWithOverrides {
        required {
            /// ID
            id: String,
        }
        optional {
            /// MCP servers that the agent can use
            mcp_servers: Vec<McpServer>,
            /// Model ID
            model: AgentModel,
            /// Skills that the agent can use
            skills: Vec<AgentSkill>,
            /// System prompt
            system: String,
            /// Tools that the agent can use
            tools: Vec<AgentTool>,
            /// Version number
            version: i64,
        }
    }
}

/// Which agent a session or deployment runs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum SessionAgentRef {
    /// A saved agent
    #[serde(rename = "agent")]
    Agent {
        /// ID
        id: String,
        /// Version number
        #[serde(default, skip_serializing_if = "Option::is_none")]
        version: Option<i64>,
    },
    /// A saved agent with some settings replaced for one session.
    #[serde(rename = "agent_with_overrides")]
    AgentWithOverrides(Box<AgentWithOverrides>),
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

request_struct! {
    /// A GitHub repository to clone into a session's container.
    pub struct GithubRepositoryResourceParams {
        required {
            /// URL
            url: String,
        }
        optional {
            /// GitHub token for cloning. Needed for private repositories
            authorization_token: SecretString,
            /// Branch or commit to check out. The default branch when unset
            checkout: RepositoryCheckout,
            /// Where it appears in the container
            mount_path: String,
        }
    }
}

/// A file, repository or memory store to put into a session's container.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum SessionResourceParams {
    /// A GitHub repository
    #[serde(rename = "github_repository")]
    GithubRepository(GithubRepositoryResourceParams),
    /// A file
    #[serde(rename = "file")]
    File {
        /// ID of the file
        file_id: String,
        /// Where it appears in the container
        #[serde(default, skip_serializing_if = "Option::is_none")]
        mount_path: Option<String>,
    },
    /// A memory store
    #[serde(rename = "memory_store")]
    MemoryStore(MemoryStoreResource),
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

request_struct! {
    /// Settings to replace in a running session's agent.
    pub struct SessionAgentUpdate {
        optional {
            /// MCP servers that the agent can use
            mcp_servers: Vec<McpServer>,
            /// Tools that the agent can use
            tools: Vec<AgentTool>,
        }
    }
}

open_string_enum! {
    /// Status to filter sessions by.
    pub enum SessionStatuses {
        /// Retrying after an error
        Rescheduling = "rescheduling",
        /// Working
        Running = "running",
        /// Waiting for input
        Idle = "idle",
        /// Ended
        Terminated = "terminated",
    }
}

request_struct! {
    /// A new token for a repository in a session.
    pub struct SessionResourceUpdateRequest {
        required {
            /// GitHub token for cloning. Needed for private repositories
            authorization_token: SecretString,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of session resources.
    pub struct SessionResourceListParams {
        optional {
            /// Page size
            limit: u32,
            /// Token from the previous page's `next_page`
            page: String,
        }
    }
}

request_struct! {
    /// Settings for a new session.
    pub struct SessionCreateRequest {
        required {
            /// The agent and the version of it to run
            agent: SessionAgentRef,
            /// ID of the environment
            environment_id: String,
        }
        optional {
            /// Whether the agent keeps working while its tools run
            async_tools: SessionAsyncTools,
            /// Spending limit. `None` means no limit
            budget: BudgetLimit,
            /// Events sent to each session as soon as it exists
            initial_events: Vec<SendEvent>,
            /// Your own key-value pairs
            metadata: HashMap<String, String>,
            /// Files, repositories and memory stores available in the container
            resources: Vec<SessionResourceParams>,
            /// Title
            title: String,
            /// IDs of the vaults whose credentials the session can use
            vault_ids: Vec<String>,
        }
    }
}

request_struct! {
    /// Changes to a session. Fields left out keep their value.
    pub struct SessionUpdateRequest {
        optional {
            /// The agent and the version of it to run
            agent: SessionAgentUpdate,
            /// IDs of the vaults whose credentials the session can use
            vault_ids: Vec<String>,
        }
        clearable {
            /// Spending limit. `None` means no limit
            budget: BudgetLimit,
            /// Your own key-value pairs
            metadata: HashMap<String, Option<String>>,
            /// Title
            title: String,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of sessions.
    pub struct SessionListParams {
        optional {
            /// ID of the agent
            agent_id: String,
            /// Version of the agent. Needs `agent_id`
            agent_version: i64,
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
            /// ID of the deployment
            deployment_id: String,
            /// Whether to include archived ones
            include_archived: bool,
            /// Page size
            limit: u32,
            /// ID of the memory store
            memory_store_id: String,
            /// Sort direction
            order: SortOrder,
            /// Token from the previous page's `next_page`
            page: String,
            /// Only sessions with one of these statuses
            statuses: Vec<SessionStatuses>,
        }
    }
}

request_struct! {
    /// Paging for a list of a session thread's events.
    pub struct SessionThreadEventListParams {
        optional {
            /// Page size
            limit: u32,
            /// Token from the previous page's `next_page`
            page: String,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of session threads.
    pub struct SessionThreadListParams {
        optional {
            /// Page size
            limit: u32,
            /// Token from the previous page's `next_page`
            page: String,
            /// Only sessions with one of these statuses
            statuses: Vec<SessionThreadStatus>,
        }
    }
}

impl Session {
    /// Whether the session waits for input or has ended.
    pub fn is_resting(&self) -> bool {
        matches!(self.status, SessionStatus::Idle | SessionStatus::Terminated)
    }
}

/// A page of sessions.
pub type SessionListResponse = TokenPage<Session>;

/// A page of session resources.
pub type SessionResourceListResponse = TokenPage<SessionResource>;

/// A page of session threads.
pub type SessionThreadListResponse = TokenPage<SessionThread>;

impl From<&str> for SessionAgentRef {
    /// The latest version of the agent with this ID.
    fn from(id: &str) -> Self {
        Self::Agent {
            id: id.to_owned(),
            version: None,
        }
    }
}

page_params!(SessionListParams, SessionResourceListParams, SessionThreadEventListParams, SessionThreadListParams; optional SessionListParams, SessionResourceListParams, SessionThreadEventListParams, SessionThreadListParams);
