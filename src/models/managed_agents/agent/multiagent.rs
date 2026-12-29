//! Agents that work together.

use crate::models::managed_agents::agent::AgentReference;
use serde::{Deserialize, Serialize};
use serde_json::Value;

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
