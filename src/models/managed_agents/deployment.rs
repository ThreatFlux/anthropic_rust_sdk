//! Deployments and their runs.

use super::agent::AgentReference;
use super::session::{
    BudgetLimit, MemoryStoreAccess, RepositoryCheckout, SendEvent, SessionAsyncTools,
    SessionResourceParams,
};
use crate::api::resource::page_params;
use crate::models::macros::{open_string_enum, request_struct, response_struct};
use crate::types::TokenPage;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

response_struct! {
    /// Why a deployment run created no session.
    pub struct DeploymentRunError {
        required {
            /// Which kind this is
            #[serde(rename = "type")]
            kind: DeploymentRunErrorKind,
            /// Readable description
            message: String,
        }
    }
}

/// What started a deployment run.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum DeploymentTrigger {
    /// By the schedule
    #[serde(rename = "schedule")]
    Schedule {
        /// When the schedule was due, before jitter
        scheduled_at: Timestamp,
    },
    /// By hand
    #[serde(rename = "manual")]
    Manual,
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

response_struct! {
    /// One attempt of a deployment to create a session.
    pub struct DeploymentRun {
        required {
            /// ID
            id: String,
            /// The agent and the version of it to run
            agent: AgentReference,
            /// When it was created
            created_at: Timestamp,
            /// ID of the deployment
            deployment_id: String,
            /// What started the run
            trigger_context: DeploymentTrigger,
        }
        optional {
            /// Why no session was created, or `None` when one was
            error: DeploymentRunError,
            /// ID of the session
            session_id: String,
        }
    }
}

/// The error that paused a deployment.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum DeploymentPausedError {
    /// `environment_archived_error`
    #[serde(rename = "environment_archived_error")]
    EnvironmentArchivedError,
    /// `agent_archived_error`
    #[serde(rename = "agent_archived_error")]
    AgentArchivedError,
    /// `environment_not_found_error`
    #[serde(rename = "environment_not_found_error")]
    EnvironmentNotFoundError,
    /// `vault_not_found_error`
    #[serde(rename = "vault_not_found_error")]
    VaultNotFoundError,
    /// `file_not_found_error`
    #[serde(rename = "file_not_found_error")]
    FileNotFoundError,
    /// `session_resource_not_found_error`
    #[serde(rename = "session_resource_not_found_error")]
    SessionResourceNotFoundError,
    /// `workspace_archived_error`
    #[serde(rename = "workspace_archived_error")]
    WorkspaceArchivedError,
    /// `organization_disabled_error`
    #[serde(rename = "organization_disabled_error")]
    OrganizationDisabledError,
    /// `memory_store_archived_error`
    #[serde(rename = "memory_store_archived_error")]
    MemoryStoreArchivedError,
    /// `skill_not_found_error`
    #[serde(rename = "skill_not_found_error")]
    SkillNotFoundError,
    /// `vault_archived_error`
    #[serde(rename = "vault_archived_error")]
    VaultArchivedError,
    /// `unknown_error`
    #[serde(rename = "unknown_error")]
    UnknownError,
    /// `self_hosted_resources_unsupported_error`
    #[serde(rename = "self_hosted_resources_unsupported_error")]
    SelfHostedResourcesUnsupportedError,
    /// `mcp_egress_blocked_error`
    #[serde(rename = "mcp_egress_blocked_error")]
    McpEgressBlockedError,
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

/// Why a deployment is paused.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum DeploymentPausedReason {
    /// By hand
    #[serde(rename = "manual")]
    Manual,
    /// An error
    #[serde(rename = "error")]
    Error {
        /// What went wrong
        error: DeploymentPausedError,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

/// A file, repository or memory store that a deployment gives to its sessions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum DeploymentResource {
    /// A GitHub repository
    #[serde(rename = "github_repository")]
    GithubRepository {
        /// URL
        url: String,
        /// Branch or commit to check out. The default branch when unset
        #[serde(default, skip_serializing_if = "Option::is_none")]
        checkout: Option<RepositoryCheckout>,
        /// Where it appears in the container
        #[serde(default, skip_serializing_if = "Option::is_none")]
        mount_path: Option<String>,
    },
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
    MemoryStore {
        /// ID of the memory store
        memory_store_id: String,
        /// Whether the agent may write to the store
        #[serde(default, skip_serializing_if = "Option::is_none")]
        access: Option<MemoryStoreAccess>,
        /// How the agent should use the store in this session
        #[serde(default, skip_serializing_if = "Option::is_none")]
        instructions: Option<String>,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

request_struct! {
    /// When a deployment runs.
    pub struct DeploymentSchedule {
        type "cron";
        required {
            /// Cron expression with five fields
            expression: String,
            /// IANA time zone of the expression
            timezone: String,
        }
        optional {
            /// When the last scheduled run started
            last_run_at: Timestamp,
            /// The next few times that the schedule is due
            upcoming_runs_at: Vec<Timestamp>,
        }
    }
}

open_string_enum! {
    /// Status of a deployment.
    pub enum DeploymentStatus {
        /// In use
        Active = "active",
        /// Paused
        Paused = "paused",
    }
}

response_struct! {
    /// An agent with the settings to start sessions by hand or on a schedule.
    pub struct Deployment {
        required {
            /// ID
            id: String,
            /// The agent and the version of it to run
            agent: AgentReference,
            /// Whether the agent keeps working while its tools run
            async_tools: SessionAsyncTools,
            /// When it was created
            created_at: Timestamp,
            /// ID of the environment
            environment_id: String,
            /// Events sent to each session as soon as it exists
            initial_events: Vec<SendEvent>,
            /// Your own key-value pairs
            metadata: HashMap<String, String>,
            /// Name
            name: String,
            /// Files, repositories and memory stores available in the container
            resources: Vec<DeploymentResource>,
            /// Current status
            status: DeploymentStatus,
            /// When it was last changed
            updated_at: Timestamp,
            /// IDs of the vaults whose credentials the session can use
            vault_ids: Vec<String>,
        }
        optional {
            /// When it was archived, or `None`
            archived_at: Timestamp,
            /// Description
            description: String,
            /// Why the deployment is paused
            paused_reason: DeploymentPausedReason,
            /// When to run. Without one, runs are started by hand
            schedule: DeploymentSchedule,
            /// Spending limit. `None` means no limit
            budget: BudgetLimit,
        }
    }
}

open_string_enum! {
    /// How a deployment run was started.
    pub enum DeploymentTriggerType {
        /// By the schedule
        Schedule = "schedule",
        /// By hand
        Manual = "manual",
    }
}

request_struct! {
    /// Filters and paging for a list of deployment runs.
    pub struct DeploymentRunListParams {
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
            /// ID of the deployment
            deployment_id: String,
            /// `true` for failed runs, `false` for runs that created a session
            has_error: bool,
            /// Page size
            limit: u32,
            /// Token from the previous page's `next_page`
            page: String,
            /// Only runs started this way
            trigger_type: DeploymentTriggerType,
        }
    }
}

request_struct! {
    /// Settings for a new deployment.
    pub struct DeploymentCreateRequest {
        required {
            /// Name
            name: String,
            /// The agent and the version of it to run
            agent: AgentReference,
            /// ID of the environment
            environment_id: String,
            /// Events sent to each session as soon as it exists
            initial_events: Vec<SendEvent>,
        }
        optional {
            /// Whether the agent keeps working while its tools run
            async_tools: SessionAsyncTools,
            /// Spending limit. `None` means no limit
            budget: BudgetLimit,
            /// Description
            description: String,
            /// Your own key-value pairs
            metadata: HashMap<String, String>,
            /// Files, repositories and memory stores available in the container
            resources: Vec<SessionResourceParams>,
            /// When to run. Without one, runs are started by hand
            schedule: DeploymentSchedule,
            /// IDs of the vaults whose credentials the session can use
            vault_ids: Vec<String>,
        }
    }
}

request_struct! {
    /// Changes to a deployment. Fields left out keep their value.
    pub struct DeploymentUpdateRequest {
        optional {
            /// The agent and the version of it to run
            agent: AgentReference,
            /// Whether the agent keeps working while its tools run
            async_tools: SessionAsyncTools,
            /// ID of the environment
            environment_id: String,
            /// Events sent to each session as soon as it exists
            initial_events: Vec<SendEvent>,
            /// Name
            name: String,
        }
        clearable {
            /// Spending limit. `None` means no limit
            budget: BudgetLimit,
            /// Description
            description: String,
            /// Your own key-value pairs
            metadata: HashMap<String, Option<String>>,
            /// Files, repositories and memory stores available in the container
            resources: Vec<SessionResourceParams>,
            /// When to run. Without one, runs are started by hand
            schedule: DeploymentSchedule,
            /// IDs of the vaults whose credentials the session can use
            vault_ids: Vec<String>,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of deployments.
    pub struct DeploymentListParams {
        optional {
            /// ID of the agent
            agent_id: String,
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
            /// Current status
            status: DeploymentStatus,
        }
    }
}

open_string_enum! {
    /// Kind of a deployment run error.
    pub enum DeploymentRunErrorKind {
        /// `environment_archived_error`
        EnvironmentArchivedError = "environment_archived_error",
        /// `agent_archived_error`
        AgentArchivedError = "agent_archived_error",
        /// `environment_not_found_error`
        EnvironmentNotFoundError = "environment_not_found_error",
        /// `vault_not_found_error`
        VaultNotFoundError = "vault_not_found_error",
        /// `vault_archived_error`
        VaultArchivedError = "vault_archived_error",
        /// `file_not_found_error`
        FileNotFoundError = "file_not_found_error",
        /// `memory_store_archived_error`
        MemoryStoreArchivedError = "memory_store_archived_error",
        /// `skill_not_found_error`
        SkillNotFoundError = "skill_not_found_error",
        /// `session_resource_not_found_error`
        SessionResourceNotFoundError = "session_resource_not_found_error",
        /// `workspace_archived_error`
        WorkspaceArchivedError = "workspace_archived_error",
        /// `organization_disabled_error`
        OrganizationDisabledError = "organization_disabled_error",
        /// `session_rate_limited_error`
        SessionRateLimitedError = "session_rate_limited_error",
        /// `session_creation_rejected_error`
        SessionCreationRejectedError = "session_creation_rejected_error",
        /// `unknown_error`
        UnknownError = "unknown_error",
        /// `self_hosted_resources_unsupported_error`
        SelfHostedResourcesUnsupportedError = "self_hosted_resources_unsupported_error",
        /// `mcp_egress_blocked_error`
        McpEgressBlockedError = "mcp_egress_blocked_error",
    }
}

/// A page of deployments.
pub type DeploymentListResponse = TokenPage<Deployment>;

/// A page of deployment runs.
pub type DeploymentRunListResponse = TokenPage<DeploymentRun>;

page_params!(DeploymentListParams, DeploymentRunListParams; optional DeploymentListParams, DeploymentRunListParams);
