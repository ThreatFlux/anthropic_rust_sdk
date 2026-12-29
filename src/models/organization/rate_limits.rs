//! Rate limits.

use crate::api::resource::page_params;
use crate::models::macros::{open_string_enum, request_struct, response_struct};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What a rate limit is for.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum RateLimitGroup {
    /// Messages, for a group of models
    #[serde(rename = "model_group")]
    ModelGroup {
        /// ID
        id: String,
        /// Name shown to people
        display_name: String,
    },
    /// Message Batches
    #[serde(rename = "batch")]
    Batch {
        /// ID
        id: String,
    },
    /// Token counting
    #[serde(rename = "token_count")]
    TokenCount {
        /// ID
        id: String,
    },
    /// Files
    #[serde(rename = "files")]
    Files {
        /// ID
        id: String,
    },
    /// Skills
    #[serde(rename = "skills")]
    Skills {
        /// ID
        id: String,
    },
    /// Web search
    #[serde(rename = "web_search")]
    WebSearch {
        /// ID
        id: String,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

response_struct! {
    /// One limit.
    pub struct RateLimitValue {
        required {
            /// Which kind this is
            #[serde(rename = "type")]
            kind: String,
            /// Value
            value: i64,
        }
    }
}

response_struct! {
    /// A rate limit of the organization.
    pub struct RateLimit {
        required {
            /// ID
            id: String,
            /// The dimensions that this row stands for
            group: RateLimitGroup,
            /// The limits
            limits: Vec<RateLimitValue>,
        }
        optional {
            /// Models
            models: Vec<String>,
        }
    }
}

/// Whether a workspace has its own value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum WorkspaceRateLimitValueSource {
    /// The workspace
    #[serde(rename = "workspace")]
    Workspace,
    /// The organization
    #[serde(rename = "organization")]
    Organization,
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

response_struct! {
    /// One limit of a workspace.
    pub struct WorkspaceRateLimitValue {
        required {
            /// Whether the workspace has its own value
            source: WorkspaceRateLimitValueSource,
            /// Which kind this is
            #[serde(rename = "type")]
            kind: String,
            /// Value
            value: i64,
        }
        optional {
            /// The organization's value of the same limit
            org_limit: i64,
        }
    }
}

response_struct! {
    /// A rate limit of a workspace.
    pub struct WorkspaceRateLimit {
        required {
            /// The dimensions that this row stands for
            group: RateLimitGroup,
            /// The limits
            limits: Vec<WorkspaceRateLimitValue>,
            /// ID of the organization's rate limit
            rate_limit_id: String,
            /// ID of the workspace
            workspace_id: String,
        }
        optional {
            /// Models
            models: Vec<String>,
        }
    }
}

open_string_enum! {
    /// Kind of rate limit to list.
    pub enum RateLimitGroupKind {
        /// Message Batches
        Batch = "batch",
        /// Files
        Files = "files",
        /// Messages, for a group of models
        ModelGroup = "model_group",
        /// Skills
        Skills = "skills",
        /// Token counting
        TokenCount = "token_count",
        /// Web search
        WebSearch = "web_search",
    }
}

open_string_enum! {
    /// What a limit counts.
    pub enum RateLimitKind {
        /// `fast_itpmca`
        FastItpmca = "fast_itpmca",
        /// `fast_otpm`
        FastOtpm = "fast_otpm",
        /// `input_tokens_per_minute`
        InputTokensPerMinute = "input_tokens_per_minute",
        /// `input_tokens_per_minute_cache_aware`
        InputTokensPerMinuteCacheAware = "input_tokens_per_minute_cache_aware",
        /// `output_tokens_per_minute`
        OutputTokensPerMinute = "output_tokens_per_minute",
        /// `requests_per_minute`
        RequestsPerMinute = "requests_per_minute",
        /// `tokens_per_day`
        TokensPerDay = "tokens_per_day",
        /// `tokens_per_minute`
        TokensPerMinute = "tokens_per_minute",
        /// `tool_uses_per_second`
        ToolUsesPerSecond = "tool_uses_per_second",
    }
}

request_struct! {
    /// A limit to set for a workspace.
    pub struct WorkspaceRateLimitUpdateValue {
        required {
            /// Which kind this is
            #[serde(rename = "type")]
            kind: RateLimitKind,
            /// Value
            value: Option<i64>,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of rate limits.
    pub struct RateLimitListParams {
        optional {
            /// Only limits of this kind
            group_type: RateLimitGroupKind,
            /// Page size
            limit: u32,
            /// Only the limits of this model
            model: String,
            /// Token from the previous page's `next_page`
            page: String,
        }
    }
}

request_struct! {
    /// Changes to a workspace rate limit. Fields left out keep their value.
    pub struct WorkspaceRateLimitUpdateRequest {
        required {
            /// The limits
            limits: Vec<WorkspaceRateLimitUpdateValue>,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of workspace rate limits.
    pub struct WorkspaceRateLimitListParams {
        optional {
            /// Only limits of this kind
            group_type: RateLimitGroupKind,
            /// Whether to include values that come from a broader level
            include_inherited: bool,
            /// Page size
            limit: u32,
            /// Token from the previous page's `next_page`
            page: String,
        }
    }
}

page_params!(RateLimitListParams, WorkspaceRateLimitListParams; optional RateLimitListParams, WorkspaceRateLimitListParams);
