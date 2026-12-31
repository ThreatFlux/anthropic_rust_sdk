//! Cost reports.

use crate::api::resource::page_params;
use crate::models::common::SortOrder;
use crate::models::macros::{open_string_enum, request_struct, response_struct};
use crate::models::organization::analytics::{
    AnalyticsActor, AnalyticsActorKind, AnalyticsBucketWidth, AnalyticsClaudeTagCategory,
    AnalyticsContextWindow, AnalyticsInferenceGeo, AnalyticsInferenceGeoFilter, AnalyticsProduct,
    AnalyticsReportProduct, AnalyticsServiceTier, AnalyticsSpeed, AnalyticsTagFilter,
    AnalyticsTokenType, AnalyticsUserActor,
};
use jiff::Timestamp;
use std::collections::HashMap;

response_struct! {
    /// Cost of a row, in cents.
    pub struct AnalyticsCostMetrics {
        required {
            /// Amount in cents, after discounts, as a decimal string
            amount: String,
            /// Currency of the amounts
            currency: String,
            /// Amount in cents at list price, as a decimal string
            list_amount: String,
        }
        optional {
            /// Number of requests
            requests: i64,
        }
    }
}

open_string_enum! {
    /// What a cost is for, managed sessions included.
    pub enum AnalyticsGroupedCostType {
        /// `code_execution`
        CodeExecution = "code_execution",
        /// `session_usage`
        SessionUsage = "session_usage",
        /// `tokens`
        Tokens = "tokens",
        /// Web search
        WebSearch = "web_search",
    }
}

response_struct! {
    /// Dimensions of a cost row. Those that were not asked for are `None`.
    pub struct AnalyticsCostGroup {
        optional {
            /// Who it is about
            actor: AnalyticsActor,
            /// Kind of identity
            actor_type: AnalyticsActorKind,
            /// ID of the agent
            agent_id: String,
            /// ID of the API key
            api_key_id: String,
            /// ID of the claude.ai project
            claude_project_id: String,
            /// What Claude was doing in Slack
            claude_tag_category: AnalyticsClaudeTagCategory,
            /// ID of the Slack user
            claude_tag_user_id: String,
            /// Price tier by context size
            context_window: AnalyticsContextWindow,
            /// What the cost is for
            cost_type: AnalyticsGroupedCostType,
            /// ID of the deployment
            deployment_id: String,
            /// ID of the environment that Claude works in
            environment_id: String,
            /// Region that inference ran in
            inference_geo: AnalyticsInferenceGeo,
            /// Model
            model: String,
            /// ID of the child organization, for a parent organization
            organization_id: String,
            /// Product that the activity was in
            product: String,
            /// ID of the RBAC group
            rbac_group_id: String,
            /// Service tier
            service_tier: AnalyticsServiceTier,
            /// ID of the session
            session_id: String,
            /// ID of the Slack channel
            slack_channel_id: String,
            /// Inference speed
            speed: AnalyticsSpeed,
            /// Tags, by namespace and key
            tags: HashMap<String, HashMap<String, Option<String>>>,
            /// Kind of token, for token costs
            token_type: AnalyticsTokenType,
            /// ID of the user profile
            user_profile_id: String,
            /// ID of the workspace
            workspace_id: String,
        }
    }
}

response_struct! {
    /// A row of cost.
    pub struct AnalyticsCostItem {
        required {
            /// Cost of this row
            cost: AnalyticsCostMetrics,
            /// End of the period, excluded
            ending_at: Timestamp,
            /// The dimensions that this row stands for
            group: AnalyticsCostGroup,
            /// Start of the period, included
            starting_at: Timestamp,
        }
    }
}

open_string_enum! {
    /// What a cost is for.
    pub enum AnalyticsCostType {
        /// `code_execution`
        CodeExecution = "code_execution",
        /// `tokens`
        Tokens = "tokens",
        /// Web search
        WebSearch = "web_search",
    }
}

response_struct! {
    /// A row in a cost bucket.
    pub struct AnalyticsCostReportResult {
        required {
            /// Amount in cents, after discounts, as a decimal string
            amount: String,
            /// Currency of the amounts
            currency: String,
            /// Amount in cents at list price, as a decimal string
            list_amount: String,
        }
        optional {
            /// What Claude was doing in Slack
            claude_tag_category: AnalyticsClaudeTagCategory,
            /// ID of the Slack user
            claude_tag_user_id: String,
            /// Price tier by context size
            context_window: AnalyticsContextWindow,
            /// What the cost is for
            cost_type: AnalyticsCostType,
            /// Region that inference ran in
            inference_geo: AnalyticsInferenceGeo,
            /// Model
            model: String,
            /// Product that the activity was in
            product: String,
            /// ID of the RBAC group
            rbac_group_id: String,
            /// Number of requests
            requests: i64,
            /// ID of the Slack channel
            slack_channel_id: String,
            /// Inference speed
            speed: AnalyticsSpeed,
            /// Kind of token, for token costs
            token_type: AnalyticsTokenType,
        }
    }
}

response_struct! {
    /// Cost in one time bucket.
    pub struct AnalyticsCostReportBucket {
        required {
            /// End of the period, excluded
            ending_at: Timestamp,
            /// One row for each group. Empty without data
            results: Vec<AnalyticsCostReportResult>,
            /// Start of the period, included
            starting_at: Timestamp,
        }
    }
}

response_struct! {
    /// Cost of one user.
    pub struct AnalyticsUserCostItem {
        required {
            /// Who it is about
            actor: AnalyticsUserActor,
            /// Amount in cents, after discounts, as a decimal string
            amount: String,
            /// Currency of the amounts
            currency: String,
            /// Amount in cents at list price, as a decimal string
            list_amount: String,
        }
        optional {
            /// What Claude was doing in Slack
            claude_tag_category: AnalyticsClaudeTagCategory,
            /// ID of the Slack user
            claude_tag_user_id: String,
            /// Price tier by context size
            context_window: AnalyticsContextWindow,
            /// What the cost is for
            cost_type: AnalyticsCostType,
            /// End of the period, excluded
            ending_at: Timestamp,
            /// Region that inference ran in
            inference_geo: AnalyticsInferenceGeo,
            /// Model
            model: String,
            /// Product that the activity was in
            product: String,
            /// ID of the RBAC group
            rbac_group_id: String,
            /// Number of requests
            requests: i64,
            /// ID of the Slack channel
            slack_channel_id: String,
            /// Inference speed
            speed: AnalyticsSpeed,
            /// Start of the period, included
            starting_at: Timestamp,
            /// Kind of token, for token costs
            token_type: AnalyticsTokenType,
        }
    }
}

open_string_enum! {
    /// What to sort cost rows by.
    pub enum AnalyticsCostOrderBy {
        /// An amount
        Amount = "amount",
        /// `list_amount`
        ListAmount = "list_amount",
        /// `time`
        Time = "time",
    }
}

open_string_enum! {
    /// Dimension to break cost buckets down by.
    pub enum AnalyticsCostReportGroupBy {
        /// `claude_tag_category`
        ClaudeTagCategory = "claude_tag_category",
        /// `claude_tag_user_id`
        ClaudeTagUserId = "claude_tag_user_id",
        /// `context_window`
        ContextWindow = "context_window",
        /// `cost_type`
        CostType = "cost_type",
        /// `inference_geo`
        InferenceGeo = "inference_geo",
        /// `model`
        Model = "model",
        /// `product`
        Product = "product",
        /// `rbac_group_id`
        RbacGroupId = "rbac_group_id",
        /// `slack_channel_id`
        SlackChannelId = "slack_channel_id",
        /// `speed`
        Speed = "speed",
        /// `token_type`
        TokenType = "token_type",
    }
}

open_string_enum! {
    /// What to sort users by, in a cost report.
    pub enum AnalyticsUserCostReportOrderBy {
        /// An amount
        Amount = "amount",
        /// `list_amount`
        ListAmount = "list_amount",
    }
}

request_struct! {
    /// Filters and paging for a list of analytics costs.
    pub struct AnalyticsCostListParams {
        required {
            /// Start of the period, included
            starting_at: Timestamp,
        }
        optional {
            /// Only these actors
            actor_ids: Vec<String>,
            /// Only these actor types
            actor_types: Vec<AnalyticsActorKind>,
            /// Only these agents
            agent_ids: Vec<String>,
            /// Only these API keys
            api_key_ids: Vec<String>,
            /// Only these Claude projects
            claude_project_ids: Vec<String>,
            /// Only these Claude tag categories
            claude_tag_categories: Vec<AnalyticsClaudeTagCategory>,
            /// Only Claude in Slack usage by these users, by Slack user ID
            claude_tag_user_ids: Vec<String>,
            /// Only these context windows
            context_windows: Vec<AnalyticsContextWindow>,
            /// Only these deployments
            deployment_ids: Vec<String>,
            /// End of the period, excluded
            ending_at: Timestamp,
            /// Only these environments
            environment_ids: Vec<String>,
            /// Whether to leave out deleted users
            exclude_deleted_users: bool,
            /// Dimensions to break the rows down by
            group_by: Vec<String>,
            /// Only these inference geos
            inference_geos: Vec<AnalyticsInferenceGeoFilter>,
            /// Page size
            limit: u32,
            /// Models
            models: Vec<String>,
            /// Sort direction
            order: SortOrder,
            /// What to sort by
            order_by: AnalyticsCostOrderBy,
            /// Only these organizations
            organization_ids: Vec<String>,
            /// Token from the previous page's `next_page`
            page: String,
            /// Only these products
            products: Vec<AnalyticsProduct>,
            /// Only these RBAC groups
            rbac_group_ids: Vec<String>,
            /// Only these service tiers
            service_tiers: Vec<AnalyticsServiceTier>,
            /// Only these sessions
            session_ids: Vec<String>,
            /// Only these Slack channels
            slack_channel_ids: Vec<String>,
            /// Only these speeds
            speeds: Vec<AnalyticsSpeed>,
            /// Tags, by namespace and key
            tags: AnalyticsTagFilter,
            time_bucket_width: AnalyticsBucketWidth,
            /// Only these user profiles
            user_profile_ids: Vec<String>,
            /// IDs of the workspaces
            workspace_ids: Vec<String>,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of analytics cost reports.
    pub struct AnalyticsCostReportListParams {
        required {
            /// Start of the period, included
            starting_at: Timestamp,
        }
        optional {
            /// Length of a time bucket
            bucket_width: AnalyticsBucketWidth,
            /// Only these Claude tag categories
            claude_tag_categories: Vec<AnalyticsClaudeTagCategory>,
            /// Only Claude in Slack usage by these users, by Slack user ID
            claude_tag_user_ids: Vec<String>,
            /// Only these context windows
            context_windows: Vec<AnalyticsContextWindow>,
            /// End of the period, excluded
            ending_at: Timestamp,
            /// Dimensions to break the rows down by
            group_by: Vec<AnalyticsCostReportGroupBy>,
            /// Only these inference geos
            inference_geos: Vec<AnalyticsInferenceGeoFilter>,
            /// Page size
            limit: u32,
            /// Models
            models: Vec<String>,
            /// Token from the previous page's `next_page`
            page: String,
            /// Only these products
            products: Vec<AnalyticsReportProduct>,
            /// Only these RBAC groups
            rbac_group_ids: Vec<String>,
            /// Only these Slack channels
            slack_channel_ids: Vec<String>,
            /// Only these speeds
            speeds: Vec<AnalyticsSpeed>,
            /// Only these users
            user_ids: Vec<String>,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of analytics user cost reports.
    pub struct AnalyticsUserCostReportListParams {
        required {
            /// Start of the period, included
            starting_at: Timestamp,
        }
        optional {
            /// Length of a time bucket
            bucket_width: AnalyticsBucketWidth,
            /// Only these Claude tag categories
            claude_tag_categories: Vec<AnalyticsClaudeTagCategory>,
            /// Only Claude in Slack usage by these users, by Slack user ID
            claude_tag_user_ids: Vec<String>,
            /// Only these context windows
            context_windows: Vec<AnalyticsContextWindow>,
            /// End of the period, excluded
            ending_at: Timestamp,
            /// Whether to leave out deleted users
            exclude_deleted_users: bool,
            /// Dimensions to break the rows down by
            group_by: Vec<AnalyticsCostReportGroupBy>,
            /// Only these inference geos
            inference_geos: Vec<AnalyticsInferenceGeoFilter>,
            /// Page size
            limit: u32,
            /// Models
            models: Vec<String>,
            /// Sort direction
            order: SortOrder,
            /// What to sort by
            order_by: AnalyticsUserCostReportOrderBy,
            /// Token from the previous page's `next_page`
            page: String,
            /// Only these products
            products: Vec<AnalyticsReportProduct>,
            /// Only these RBAC groups
            rbac_group_ids: Vec<String>,
            /// Only these Slack channels
            slack_channel_ids: Vec<String>,
            /// Only these speeds
            speeds: Vec<AnalyticsSpeed>,
            /// Only these users
            user_ids: Vec<String>,
        }
    }
}

page_params!(AnalyticsCostListParams, AnalyticsCostReportListParams, AnalyticsUserCostReportListParams; optional );
