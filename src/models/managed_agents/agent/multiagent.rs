//! Agents that work together.

use crate::models::macros::open_tagged_enum;
use crate::models::managed_agents::agent::AgentReference;

open_tagged_enum! {
    /// An agent that a coordinator may start.
    #[derive(Debug, Clone, PartialEq)]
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
    }
}

open_tagged_enum! {
    /// Whether the primary thread can consult an advisor model.
    #[derive(Debug, Clone, PartialEq)]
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
    }
}

open_tagged_enum! {
    /// Whether unsaved agents may be started.
    #[derive(Debug, Clone, PartialEq)]
    pub enum MultiagentInlineAgents {
        /// Switched on
        #[serde(rename = "enabled")]
        Enabled,
        /// Switched off
        #[serde(rename = "disabled")]
        Disabled,
    }
}

open_tagged_enum! {
    /// Whether session threads may be started.
    #[derive(Debug, Clone, PartialEq)]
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
    }
}

open_tagged_enum! {
    /// Whether workflow runs may be started.
    #[derive(Debug, Clone, PartialEq)]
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
    }
}

open_tagged_enum! {
    /// How an agent works with other agents.
    #[derive(Debug, Clone, PartialEq)]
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
    }
}

open_tagged_enum! {
    /// An agent to put on a coordinator's list.
    ///
    /// The API also takes a bare agent ID. JSON with one reads as `Unknown` and is
    /// sent as it is.
    #[derive(Debug, Clone, PartialEq)]
    pub enum MultiagentRosterEntry or String {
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
    }
}

open_tagged_enum! {
    /// A saved agent that may be started.
    ///
    /// The API also takes a bare agent ID. JSON with one reads as `Unknown` and is
    /// sent as it is.
    #[derive(Debug, Clone, PartialEq)]
    pub enum MultiagentPredefinedAgent or String {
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
    }
}

open_tagged_enum! {
    /// Whether session threads may be started, and with which agents.
    #[derive(Debug, Clone, PartialEq)]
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
    }
}

open_tagged_enum! {
    /// Whether workflow runs may be started, and with which agents.
    #[derive(Debug, Clone, PartialEq)]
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
    }
}

open_tagged_enum! {
    /// How an agent should work with other agents.
    #[derive(Debug, Clone, PartialEq)]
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
    }
}
