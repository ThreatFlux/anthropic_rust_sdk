//! Threads of a session.

use crate::api::resource::page_params;
use crate::models::macros::{open_string_enum, request_struct, response_struct};
use crate::models::managed_agents::agent::{
    AgentModel, AgentSkill, AgentTool, ExecutionIdentity, McpServer,
};
use crate::models::managed_agents::session::{
    MonetaryAmount, SessionCacheCreationUsage, SessionServerToolUsage,
};
use crate::types::TokenPage;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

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

/// A page of session threads.
pub type SessionThreadListResponse = TokenPage<SessionThread>;

page_params!(SessionThreadEventListParams, SessionThreadListParams; optional SessionThreadEventListParams, SessionThreadListParams);
