//! Dreams API models (research preview: dreaming-2026-04-21).

use super::macros::{open_string_enum, request_struct, response_struct};
use crate::types::{Pagination, TokenPage};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What a dream reads. A request takes one memory store and one list of
/// sessions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[non_exhaustive]
pub enum DreamInput {
    /// The memory store to reorganize
    MemoryStore { memory_store_id: String },
    /// Up to 100 sessions whose transcripts are read
    Sessions { session_ids: Vec<String> },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

/// Where a dream writes its result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[non_exhaustive]
pub enum DreamOutputBehavior {
    /// Into a new memory store, which is the default
    CreateNew,
    /// Into the memory store that the dream reads
    UpdateExisting {
        /// The same ID as in the `memory_store` input
        memory_store_id: String,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

response_struct! {
    /// A memory store written by a Dream.
    #[derive(Eq)]
    pub struct DreamOutput {
        required {
            /// ID of the memory store
            memory_store_id: String,
            /// Object type, `memory_store`
            #[serde(rename = "type")]
            object_type: String,
        }
    }
}

/// Model configuration applied to every Dream pipeline stage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DreamModelConfig {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speed: Option<String>,
}

/// Model selector accepted by the create endpoint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DreamModel {
    Id(String),
    Config(DreamModelConfig),
}

impl From<String> for DreamModel {
    fn from(value: String) -> Self {
        Self::Id(value)
    }
}

impl From<&str> for DreamModel {
    fn from(value: &str) -> Self {
        Self::Id(value.to_string())
    }
}

impl From<DreamModelConfig> for DreamModel {
    fn from(value: DreamModelConfig) -> Self {
        Self::Config(value)
    }
}

open_string_enum! {
    /// Dream lifecycle status.
    pub enum DreamStatus {
        /// Waiting to start
        Pending = "pending",
        /// Reading its inputs and writing its result
        Running = "running",
        /// Ended with a complete result
        Completed = "completed",
        /// Ended with an error
        Failed = "failed",
        /// Ended by a cancel request
        Canceled = "canceled",
    }
}

response_struct! {
    /// Dream failure details.
    #[derive(Eq)]
    pub struct DreamError {
        required {
            /// Explanation for people
            message: String,
            /// Error code, such as `timeout`
            #[serde(rename = "type")]
            error_type: String,
        }
    }
}

response_struct! {
    /// Aggregate token usage across all Dream pipeline stages.
    #[derive(Eq, Default)]
    pub struct DreamUsage {
        required {
            /// Input tokens written to the prompt cache
            #[serde(default)]
            cache_creation_input_tokens: u64,
            /// Input tokens read from the prompt cache
            #[serde(default)]
            cache_read_input_tokens: u64,
            /// Other input tokens
            #[serde(default)]
            input_tokens: u64,
            /// Output tokens
            #[serde(default)]
            output_tokens: u64,
        }
    }
}

response_struct! {
    /// An asynchronous memory-consolidation job.
    pub struct Dream {
        required {
            /// ID
            id: String,
            /// When it was created
            created_at: Timestamp,
            /// What it reads
            inputs: Vec<DreamInput>,
            /// The model that runs it
            model: DreamModelConfig,
            /// Where it writes its result. Empty until the memory store is known.
            outputs: Vec<DreamOutput>,
            /// Where it is in its lifecycle
            status: DreamStatus,
            /// Object type, `dream`
            #[serde(rename = "type")]
            object_type: String,
            /// Tokens used so far
            usage: DreamUsage,
        }
        optional {
            /// When it was archived
            archived_at: Timestamp,
            /// When it completed, failed or was canceled
            ended_at: Timestamp,
            /// Why it failed
            error: DreamError,
            /// The guidance it was given
            instructions: String,
            /// Whether it writes into a new memory store or the one it reads
            output_behavior: DreamOutputBehavior,
            /// The session that runs it, once started
            session_id: String,
        }
    }
}

request_struct! {
    /// Request body for creating a Dream.
    pub struct DreamCreateRequest {
        required {
            /// One memory store and one list of sessions
            inputs: Vec<DreamInput>,
            /// The model to run it with
            model: DreamModel,
        }
        optional {
            /// Guidance on what to look for and how to organize the result
            instructions: String,
            /// Where to write the result; a new memory store by default
            output_behavior: DreamOutputBehavior,
        }
    }
}

/// Filters supported by the Dreams list endpoint.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DreamListParams {
    pub pagination: Option<Pagination>,
    pub created_at_gt: Option<String>,
    pub created_at_lt: Option<String>,
    pub include_archived: Option<bool>,
    pub statuses: Vec<DreamStatus>,
}

impl DreamListParams {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn pagination(mut self, pagination: Pagination) -> Self {
        self.pagination = Some(pagination);
        self
    }

    pub fn include_archived(mut self, include_archived: bool) -> Self {
        self.include_archived = Some(include_archived);
        self
    }

    pub fn created_after(mut self, value: impl Into<String>) -> Self {
        self.created_at_gt = Some(value.into());
        self
    }

    pub fn created_before(mut self, value: impl Into<String>) -> Self {
        self.created_at_lt = Some(value.into());
        self
    }

    pub fn status(mut self, status: DreamStatus) -> Self {
        self.statuses.push(status);
        self
    }
}

/// Cursor response from the Dreams list endpoint.
pub type DreamListResponse = TokenPage<Dream>;
