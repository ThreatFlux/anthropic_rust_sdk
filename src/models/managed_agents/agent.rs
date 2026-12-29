//! Saved agents and what they are made of.

mod multiagent;
mod tool;

pub use multiagent::*;
pub use tool::*;

use crate::api::resource::page_params;
use crate::models::macros::{open_string_enum, request_struct, response_struct};
use crate::types::TokenPage;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

/// Whose identity a run acts as.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum ExecutionIdentity {
    /// An IAM role of yours
    #[serde(rename = "aws_role")]
    AwsRole {
        /// ARN of the IAM role
        role_arn: String,
    },
    /// The workspace's service account
    #[serde(rename = "service_account")]
    ServiceAccount,
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

request_struct! {
    /// An MCP server that an agent can use, reached by URL.
    pub struct McpServer {
        type "url";
        required {
            /// Name
            name: String,
            /// URL
            url: String,
        }
    }
}

/// How much work the model puts into each inference call.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum AgentEffort {
    /// `low`
    #[serde(rename = "low")]
    Low,
    /// `medium`
    #[serde(rename = "medium")]
    Medium,
    /// `high`
    #[serde(rename = "high")]
    High,
    /// `xhigh`
    #[serde(rename = "xhigh")]
    Xhigh,
    /// `max`
    #[serde(rename = "max")]
    Max,
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

open_string_enum! {
    /// Inference speed.
    pub enum AgentSpeed {
        /// Normal speed
        Standard = "standard",
        /// Faster output at a higher price
        Fast = "fast",
    }
}

request_struct! {
    /// The model that powers an agent, with its settings.
    pub struct AgentModel {
        required {
            /// ID
            id: String,
        }
        optional {
            /// How much work the model puts into each inference call
            effort: AgentEffort,
            /// Region that inference runs in. The workspace default applies when unset
            inference_geo: String,
            /// Inference speed
            speed: AgentSpeed,
        }
    }
}

request_struct! {
    /// A saved agent at one version.
    pub struct AgentReference {
        type "agent";
        required {
            /// ID
            id: String,
        }
        optional {
            /// Version number
            version: i64,
        }
    }
}

/// A skill that an agent can use.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum AgentSkill {
    /// A skill from Anthropic
    #[serde(rename = "anthropic")]
    Anthropic {
        /// ID of the skill
        skill_id: String,
        /// Version number
        #[serde(default, skip_serializing_if = "Option::is_none")]
        version: Option<String>,
    },
    /// A skill of your own
    #[serde(rename = "custom")]
    Custom {
        /// ID of the skill
        skill_id: String,
        /// Version number
        #[serde(default, skip_serializing_if = "Option::is_none")]
        version: Option<String>,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

response_struct! {
    /// A saved, versioned agent.
    pub struct Agent {
        required {
            /// ID
            id: String,
            /// When it was created
            created_at: Timestamp,
            /// Identity that runs act as
            execution_identity: ExecutionIdentity,
            /// MCP servers that the agent can use
            mcp_servers: Vec<McpServer>,
            /// Your own key-value pairs
            metadata: HashMap<String, String>,
            /// Model ID
            model: AgentModel,
            /// Name
            name: String,
            /// Skills that the agent can use
            skills: Vec<AgentSkill>,
            /// Tools that the agent can use
            tools: Vec<AgentTool>,
            /// When it was last changed
            updated_at: Timestamp,
            /// Version number
            version: i64,
        }
        optional {
            /// When it was archived, or `None`
            archived_at: Timestamp,
            /// Description
            description: String,
            /// How the agent works with other agents
            multiagent: Multiagent,
            /// System prompt
            system: String,
        }
    }
}

request_struct! {
    /// Settings for a new agent.
    pub struct AgentCreateRequest {
        required {
            /// Name
            name: String,
            /// Model ID
            model: AgentModel,
        }
        optional {
            /// Description
            description: String,
            /// Identity that runs act as
            execution_identity: ExecutionIdentity,
            /// MCP servers that the agent can use
            mcp_servers: Vec<McpServer>,
            /// Your own key-value pairs
            metadata: HashMap<String, String>,
            /// How the agent works with other agents
            multiagent: MultiagentParams,
            /// Skills that the agent can use
            skills: Vec<AgentSkill>,
            /// System prompt
            system: String,
            /// Tools that the agent can use
            tools: Vec<AgentTool>,
        }
    }
}

request_struct! {
    /// Which version of an agent to get.
    pub struct AgentGetParams {
        optional {
            /// Which version to return. The latest when unset
            version: i64,
        }
    }
}

request_struct! {
    /// Changes to an agent, which create a new version. Fields left out keep their value.
    pub struct AgentUpdateRequest {
        optional {
            /// Model ID
            model: AgentModel,
            /// Name
            name: String,
            /// Version that the change is based on. The call fails if a newer one exists
            version: i64,
        }
        clearable {
            /// Description
            description: String,
            /// Identity that runs act as
            execution_identity: ExecutionIdentity,
            /// MCP servers that the agent can use
            mcp_servers: Vec<McpServer>,
            /// Your own key-value pairs
            metadata: HashMap<String, Option<String>>,
            /// How the agent works with other agents
            multiagent: MultiagentParams,
            /// Skills that the agent can use
            skills: Vec<AgentSkill>,
            /// System prompt
            system: String,
            /// Tools that the agent can use
            tools: Vec<AgentTool>,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of agents.
    pub struct AgentListParams {
        optional {
            /// Created at or after this time
            #[serde(rename = "created_at[gte]")]
            created_at_gte: Timestamp,
            /// Created at or before this time
            #[serde(rename = "created_at[lte]")]
            created_at_lte: Timestamp,
            /// Whether to include archived ones
            include_archived: bool,
            /// Page size
            limit: u32,
            /// Token from the previous page's `next_page`
            page: String,
        }
    }
}

request_struct! {
    /// Paging for a list of an agent's versions.
    pub struct AgentVersionListParams {
        optional {
            /// Page size
            limit: u32,
            /// Token from the previous page's `next_page`
            page: String,
        }
    }
}

impl From<String> for AgentModel {
    /// The model with this ID and default settings.
    fn from(id: String) -> Self {
        Self::new(id)
    }
}

impl From<&str> for AgentModel {
    /// The model with this ID and default settings.
    fn from(id: &str) -> Self {
        Self::new(id)
    }
}

impl From<String> for AgentReference {
    /// The latest version of the agent with this ID.
    fn from(id: String) -> Self {
        Self::new(id)
    }
}

impl From<&str> for AgentReference {
    /// The latest version of the agent with this ID.
    fn from(id: &str) -> Self {
        Self::new(id)
    }
}

/// A page of agents.
pub type AgentListResponse = TokenPage<Agent>;

page_params!(AgentListParams, AgentVersionListParams; optional AgentListParams, AgentVersionListParams);
