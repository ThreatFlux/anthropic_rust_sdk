//! Environments and their work queues.

use crate::api::resource::page_params;
use crate::models::macros::{open_string_enum, request_struct, response_struct};
use crate::models::secret::SecretString;
use crate::types::TokenPage;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

/// What a container can reach over the network.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum NetworkingConfig {
    /// Any host
    #[serde(rename = "unrestricted")]
    Unrestricted,
    /// Only the hosts listed
    #[serde(rename = "limited")]
    Limited {
        /// Whether the agent's MCP servers are reachable without being in `allowed_hosts`
        #[serde(default, skip_serializing_if = "Option::is_none")]
        allow_mcp_servers: Option<bool>,
        /// Whether public package registries are reachable without being in `allowed_hosts`
        #[serde(default, skip_serializing_if = "Option::is_none")]
        allow_package_managers: Option<bool>,
        /// Domains that the container can reach
        #[serde(default, skip_serializing_if = "Option::is_none")]
        allowed_hosts: Option<Vec<String>>,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

request_struct! {
    /// Packages to install in a container, by package manager.
    pub struct EnvironmentPackages {
        optional {
            /// Debian and Ubuntu packages
            apt: Vec<String>,
            /// Rust packages
            cargo: Vec<String>,
            /// Ruby packages
            gem: Vec<String>,
            /// Go packages
            go: Vec<String>,
            /// Node.js packages
            npm: Vec<String>,
            /// Python packages
            pip: Vec<String>,
        }
    }
}

/// Where sessions run.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum EnvironmentConfig {
    /// A container run by Anthropic
    #[serde(rename = "cloud")]
    Cloud {
        /// What can be reached over the network
        #[serde(default, skip_serializing_if = "Option::is_none")]
        networking: Option<NetworkingConfig>,
        /// Packages to install in the container
        #[serde(default, skip_serializing_if = "Option::is_none")]
        packages: Option<EnvironmentPackages>,
    },
    /// A container on your own machines
    #[serde(rename = "self_hosted")]
    SelfHosted,
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

open_string_enum! {
    /// Who can see an environment.
    pub enum EnvironmentScope {
        /// Everyone in the organization
        Organization = "organization",
        /// Only its creator
        Account = "account",
    }
}

response_struct! {
    /// A saved setup for the containers that sessions run in.
    pub struct Environment {
        required {
            /// ID
            id: String,
            /// Where sessions run and how the container is set up
            config: EnvironmentConfig,
            /// When it was created
            created_at: Timestamp,
            /// Your own key-value pairs
            metadata: HashMap<String, String>,
            /// Name
            name: String,
            /// When it was last changed
            updated_at: Timestamp,
        }
        optional {
            /// When it was archived, or `None`
            archived_at: Timestamp,
            /// Description
            description: String,
            /// Who can see the environment
            scope: EnvironmentScope,
        }
    }
}

response_struct! {
    /// Confirms that an environment was deleted.
    pub struct DeletedEnvironment {
        required {
            /// ID
            id: String,
            /// ID of the environment
            environment_id: String,
        }
    }
}

response_struct! {
    /// The session that a work item is about.
    pub struct EnvironmentWorkSession {
        required {
            /// ID
            id: String,
        }
    }
}

open_string_enum! {
    /// State of a work item.
    pub enum EnvironmentWorkState {
        /// Waiting for a worker
        Queued = "queued",
        /// A worker has taken it
        Starting = "starting",
        /// In use
        Active = "active",
        /// Winding down
        Stopping = "stopping",
        /// Stopped
        Stopped = "stopped",
    }
}

response_struct! {
    /// A session waiting for one of your own workers.
    pub struct EnvironmentWork {
        required {
            /// ID
            id: String,
            /// When it was created
            created_at: Timestamp,
            /// The session to work on
            data: EnvironmentWorkSession,
            /// ID of the environment
            environment_id: String,
            /// Your own key-value pairs
            metadata: HashMap<String, String>,
            /// State of the item
            state: EnvironmentWorkState,
        }
        optional {
            /// When a worker took on the item
            acknowledged_at: Timestamp,
            /// When the last heartbeat arrived
            latest_heartbeat_at: Timestamp,
            /// Credentials for this item. Only some polls return them
            secret: SecretString,
            /// When work started
            started_at: Timestamp,
            /// When a stop was requested
            stop_requested_at: Timestamp,
            /// When work stopped
            stopped_at: Timestamp,
        }
    }
}

response_struct! {
    /// Result of a worker's heartbeat.
    pub struct EnvironmentWorkHeartbeat {
        required {
            /// Time of the last recorded heartbeat. Send it back as `expected_last_heartbeat`
            last_heartbeat: String,
            /// Whether this heartbeat extended the lease
            lease_extended: bool,
            /// State of the item
            state: EnvironmentWorkState,
            /// How long the lease now lasts
            ttl_seconds: i64,
        }
    }
}

response_struct! {
    /// How busy an environment's work queue is.
    pub struct EnvironmentWorkQueueStats {
        required {
            /// Items waiting to be picked up
            depth: i64,
            /// Items that a worker polled but has not acknowledged
            pending: i64,
        }
        optional {
            /// When the oldest item in the queue was added
            oldest_queued_at: Timestamp,
            /// Workers that polled in the last 30 seconds. Only workers that send an ID count
            workers_polling: i64,
        }
    }
}

request_struct! {
    /// Settings for a new environment.
    pub struct EnvironmentCreateRequest {
        required {
            /// Name
            name: String,
        }
        optional {
            /// Where sessions run and how the container is set up
            config: EnvironmentConfig,
            /// Description
            description: String,
            /// Your own key-value pairs
            metadata: HashMap<String, String>,
            /// Who can see the environment
            scope: EnvironmentScope,
        }
    }
}

request_struct! {
    /// Changes to an environment. Fields left out keep their value.
    pub struct EnvironmentUpdateRequest {
        optional {
            /// Your own key-value pairs
            metadata: HashMap<String, Option<String>>,
        }
        clearable {
            /// Where sessions run and how the container is set up
            config: EnvironmentConfig,
            /// Description
            description: String,
            /// Name
            name: String,
            /// Who can see the environment
            scope: EnvironmentScope,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of environments.
    pub struct EnvironmentListParams {
        optional {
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
    /// Changes to an environment work. Fields left out keep their value.
    pub struct EnvironmentWorkUpdateRequest {
        required {
            /// Your own key-value pairs
            metadata: HashMap<String, Option<String>>,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of environment works.
    pub struct EnvironmentWorkListParams {
        optional {
            /// Page size
            limit: u32,
            /// Token from the previous page's `next_page`
            page: String,
        }
    }
}

request_struct! {
    /// Options of a heartbeat.
    pub struct EnvironmentWorkHeartbeatParams {
        optional {
            /// How long the lease should last
            desired_ttl_seconds: i64,
            /// Extend the lease only if this is still the last heartbeat. `NO_HEARTBEAT` claims
            /// a new item
            expected_last_heartbeat: String,
        }
    }
}

request_struct! {
    /// How long to wait for work, and what to reclaim.
    pub struct EnvironmentWorkPollParams {
        optional {
            /// How long to wait for an item, from 1 to 999 milliseconds
            block_ms: i64,
            /// Hand out unacknowledged items again after this many milliseconds
            reclaim_older_than_ms: i64,
        }
    }
}

request_struct! {
    /// How to stop a work item.
    pub struct EnvironmentWorkStopRequest {
        optional {
            /// Stop at once instead of letting the work wind down
            force: bool,
        }
    }
}

/// A page of environments.
pub type EnvironmentListResponse = TokenPage<Environment>;

page_params!(EnvironmentListParams, EnvironmentWorkListParams; optional EnvironmentListParams, EnvironmentWorkListParams);
