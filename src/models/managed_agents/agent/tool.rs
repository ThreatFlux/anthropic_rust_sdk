//! Tools of an agent and when they may run.

use crate::models::macros::{open_string_enum, request_struct};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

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
