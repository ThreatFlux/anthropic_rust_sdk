//! Saved agents and what they are made of.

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

/// An agent that a coordinator may start.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum MultiagentCoordinatorAgent {
    /// A saved agent
    #[serde(rename = "agent")]
    Agent {
        /// ID
        id: String,
        /// Version number
        #[serde(default, skip_serializing_if = "Option::is_none")]
        version: Option<i64>,
    },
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

/// Whether the primary thread can consult an advisor model.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum MultiagentAdvisor {
    /// Switched on
    #[serde(rename = "enabled")]
    Enabled {
        /// Model ID
        model: String,
    },
    /// Switched off
    #[serde(rename = "disabled")]
    Disabled,
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

/// Whether unsaved agents may be started.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum MultiagentInlineAgents {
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

/// Whether session threads may be started.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum MultiagentSubagents {
    /// Switched on
    #[serde(rename = "enabled")]
    Enabled {
        /// Whether the agent may define unsaved agents when it starts session threads
        inline_agents: MultiagentInlineAgents,
        /// Saved agents that this agent may start as session threads
        predefined_agents: Vec<AgentReference>,
    },
    /// Switched off
    #[serde(rename = "disabled")]
    Disabled,
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

/// Whether workflow runs may be started.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum MultiagentWorkflows {
    /// Switched on
    #[serde(rename = "enabled")]
    Enabled {
        /// Whether the agent may define unsaved agents when it starts session threads
        inline_agents: MultiagentInlineAgents,
        /// Saved agents that this agent may start as session threads
        predefined_agents: Vec<AgentReference>,
    },
    /// Switched off
    #[serde(rename = "disabled")]
    Disabled,
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

/// How an agent works with other agents.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum Multiagent {
    /// A coordinator with a list of agents
    #[serde(rename = "coordinator")]
    Coordinator {
        /// Agents that the coordinator may start as session threads
        agents: Vec<MultiagentCoordinatorAgent>,
    },
    /// Advisor, session threads and workflow runs, each switched on separately
    #[serde(rename = "multiagent_20261001")]
    Multiagent {
        /// Whether the primary thread can consult an advisor model
        advisor: MultiagentAdvisor,
        /// Whether the agent can start session threads
        subagents: MultiagentSubagents,
        /// Whether the agent can start workflow runs
        workflows: MultiagentWorkflows,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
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

request_struct! {
    /// Settings of one built-in tool. Which ones apply depends on the tool.
    pub struct AgentToolConfig {
        required {
            /// Which tool these settings are for
            name: AgentToolName,
        }
        optional {
            /// Whether the tool is available to the agent
            enabled: bool,
            /// When a call needs confirmation
            permission_policy: PermissionPolicy,
            /// Where the URLs that the tool may fetch can come from
            url_sources: WebFetchUrlSources,
            /// Only these domains are used
            allowed_domains: Vec<String>,
            /// These domains are never used
            blocked_domains: Vec<String>,
            /// Most tokens of page content to put into the context
            max_content_tokens: i64,
            /// Approximate location used to localize search results
            user_location: UserLocation,
        }
    }
}

/// When a tool call needs confirmation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum PermissionPolicy {
    /// Every call runs
    #[serde(rename = "always_allow")]
    AlwaysAllow,
    /// Every call waits for confirmation
    #[serde(rename = "always_ask")]
    AlwaysAsk,
    /// A classifier decides call by call
    #[serde(rename = "auto")]
    Auto,
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

request_struct! {
    /// Settings of the built-in tools without settings of their own.
    pub struct AgentToolDefaults {
        optional {
            /// Whether the tool is available to the agent
            enabled: bool,
            /// When a call needs confirmation
            permission_policy: PermissionPolicy,
        }
    }
}

request_struct! {
    /// Settings of one tool of an MCP server.
    pub struct McpToolConfig {
        required {
            /// Which tool of the server these settings are for
            name: String,
        }
        optional {
            /// Whether the tool is available to the agent
            enabled: bool,
            /// When a call needs confirmation
            permission_policy: PermissionPolicy,
        }
    }
}

request_struct! {
    /// Settings of an MCP server's tools without settings of their own.
    pub struct McpToolDefaults {
        optional {
            /// Whether the tool is available to the agent
            enabled: bool,
            /// When a call needs confirmation
            permission_policy: PermissionPolicy,
        }
    }
}

request_struct! {
    /// JSON Schema of a custom tool's input.
    pub struct CustomToolInputSchema {
        type "object";
        optional {
            /// Schema of each property, by name
            properties: HashMap<String, Value>,
            /// Names of the required properties
            required: Vec<String>,
        }
    }
}

request_struct! {
    /// A tool that your own code runs.
    pub struct CustomTool {
        required {
            /// Name
            name: String,
            /// Description
            description: String,
            /// JSON Schema of the tool's input
            input_schema: CustomToolInputSchema,
        }
        optional {
            /// When a call needs confirmation
            permission_policy: PermissionPolicy,
        }
    }
}

/// Tools of a saved agent, with every setting filled in.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum AgentTool {
    /// The built-in tools
    #[serde(rename = "agent_toolset_20260401")]
    AgentToolset {
        /// Settings of single tools, which override `default_config`
        #[serde(default, skip_serializing_if = "Option::is_none")]
        configs: Option<Vec<AgentToolConfig>>,
        /// Settings of the tools that `configs` does not list
        #[serde(default, skip_serializing_if = "Option::is_none")]
        default_config: Option<AgentToolDefaults>,
    },
    /// The tools of an MCP server
    #[serde(rename = "mcp_toolset")]
    McpToolset {
        /// Settings of single tools, which override `default_config`
        #[serde(default, skip_serializing_if = "Option::is_none")]
        configs: Option<Vec<McpToolConfig>>,
        /// Settings of the tools that `configs` does not list
        #[serde(default, skip_serializing_if = "Option::is_none")]
        default_config: Option<McpToolDefaults>,
        /// Name of the MCP server, as in the agent's `mcp_servers`
        mcp_server_name: String,
    },
    /// A skill of your own
    #[serde(rename = "custom")]
    Custom(CustomTool),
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

/// An agent to put on a coordinator's list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum MultiagentRosterEntry {
    /// A saved agent
    #[serde(rename = "agent")]
    Agent {
        /// ID
        id: String,
        /// Version number
        #[serde(default, skip_serializing_if = "Option::is_none")]
        version: Option<i64>,
    },
    /// The agent itself
    #[serde(rename = "self")]
    ThisAgent,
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

/// A saved agent that may be started.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum MultiagentPredefinedAgent {
    /// A saved agent
    #[serde(rename = "agent")]
    Agent {
        /// ID
        id: String,
        /// Version number
        #[serde(default, skip_serializing_if = "Option::is_none")]
        version: Option<i64>,
    },
    /// The agent itself
    #[serde(rename = "self")]
    ThisAgent,
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

/// Whether session threads may be started, and with which agents.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum MultiagentSubagentsParams {
    /// Switched on
    #[serde(rename = "enabled")]
    Enabled {
        /// Whether the agent may define unsaved agents when it starts session threads
        #[serde(default, skip_serializing_if = "Option::is_none")]
        inline_agents: Option<MultiagentInlineAgents>,
        /// Saved agents that this agent may start as session threads
        #[serde(default, skip_serializing_if = "Option::is_none")]
        predefined_agents: Option<Vec<MultiagentPredefinedAgent>>,
    },
    /// Switched off
    #[serde(rename = "disabled")]
    Disabled,
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

/// Whether workflow runs may be started, and with which agents.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum MultiagentWorkflowsParams {
    /// Switched on
    #[serde(rename = "enabled")]
    Enabled {
        /// Whether the agent may define unsaved agents when it starts session threads
        #[serde(default, skip_serializing_if = "Option::is_none")]
        inline_agents: Option<MultiagentInlineAgents>,
        /// Saved agents that this agent may start as session threads
        #[serde(default, skip_serializing_if = "Option::is_none")]
        predefined_agents: Option<Vec<MultiagentPredefinedAgent>>,
    },
    /// Switched off
    #[serde(rename = "disabled")]
    Disabled,
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

/// How an agent should work with other agents.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum MultiagentParams {
    /// A coordinator with a list of agents
    #[serde(rename = "coordinator")]
    Coordinator {
        /// Agents that the coordinator may start as session threads
        agents: Vec<MultiagentRosterEntry>,
    },
    /// Advisor, session threads and workflow runs, each switched on separately
    #[serde(rename = "multiagent_20261001")]
    Multiagent {
        /// Whether the primary thread can consult an advisor model
        #[serde(default, skip_serializing_if = "Option::is_none")]
        advisor: Option<MultiagentAdvisor>,
        /// Whether the agent can start session threads
        #[serde(default, skip_serializing_if = "Option::is_none")]
        subagents: Option<MultiagentSubagentsParams>,
        /// Whether the agent can start workflow runs
        #[serde(default, skip_serializing_if = "Option::is_none")]
        workflows: Option<MultiagentWorkflowsParams>,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

request_struct! {
    /// A tool whose results count as a source of URLs.
    pub struct WebFetchUrlSourceToolReference {
        type "tool_reference";
        required {
            /// Name
            name: String,
        }
    }
}

/// Which tools' results count as a source of URLs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum WebFetchUrlSourceToolFilter {
    /// `all`
    #[serde(rename = "all")]
    All,
    /// None
    #[serde(rename = "none")]
    None,
    /// `only`
    #[serde(rename = "only")]
    Only {
        /// Tools that the agent can use
        tools: Vec<WebFetchUrlSourceToolReference>,
    },
    /// `except`
    #[serde(rename = "except")]
    Except {
        /// Tools that the agent can use
        tools: Vec<WebFetchUrlSourceToolReference>,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

/// Whether user messages count as a source of URLs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum WebFetchUrlSourceUserInput {
    /// `all`
    #[serde(rename = "all")]
    All,
    /// None
    #[serde(rename = "none")]
    None,
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

request_struct! {
    /// Where the URLs that web fetch may open can come from.
    pub struct WebFetchUrlSources {
        optional {
            /// Which custom tools' results count
            client_tool_results: WebFetchUrlSourceToolFilter,
            /// Which server tools' results count
            server_tool_results: WebFetchUrlSourceToolFilter,
            /// Whether URLs in user messages count
            user_input: WebFetchUrlSourceUserInput,
        }
    }
}

request_struct! {
    /// Approximate location of the user.
    pub struct UserLocation {
        type "approximate";
        optional {
            /// City
            city: String,
            /// Two-letter country code
            country: String,
            /// State or region
            region: String,
            /// IANA time zone of the expression
            timezone: String,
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

open_string_enum! {
    /// A built-in tool.
    pub enum AgentToolName {
        /// `bash`
        Bash = "bash",
        /// `edit`
        Edit = "edit",
        /// `read`
        Read = "read",
        /// `write`
        Write = "write",
        /// `glob`
        Glob = "glob",
        /// `grep`
        Grep = "grep",
        /// `web_fetch`
        WebFetch = "web_fetch",
        /// `web_search`
        WebSearch = "web_search",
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
