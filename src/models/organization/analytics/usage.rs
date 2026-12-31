//! Usage reports, and what they can be grouped by.

use crate::api::resource::page_params;
use crate::models::common::SortOrder;
use crate::models::macros::{open_string_enum, open_tagged_enum, request_struct, response_struct};
use crate::models::organization::analytics::{
    AnalyticsBucketWidth, AnalyticsProduct, AnalyticsReportProduct, AnalyticsTagFilter,
};
use jiff::Timestamp;
use std::collections::HashMap;

response_struct! {
    /// The user whose activity a row covers.
    pub struct AnalyticsReportUserActor {
        required {
            /// Whether the account is gone or no longer a member
            deleted: bool,
            /// ID of the user
            user_id: String,
        }
        optional {
            /// Email address. `None` for deleted accounts, service accounts and some past
            /// members
            email_address: String,
            /// Name
            name: String,
        }
    }
}

open_tagged_enum! {
    /// Who vouched for a federated identity.
    #[derive(Debug, Clone, PartialEq)]
    pub enum AnalyticsFederatedActorProvider {
        /// Amazon Web Services
        #[serde(rename = "aws")]
        Aws {
            /// ID of the AWS account
            account_id: String,
            /// ARN, signed by AWS, of the IAM principal that made the requests
            signed_principal: String,
        },
        /// Microsoft Azure
        #[serde(rename = "azure")]
        Azure {
            /// ID of the Azure subscription
            subscription_id: String,
        },
        /// Google Cloud
        #[serde(rename = "gcp")]
        Gcp {
            /// Number of the Google Cloud project
            project_number: String,
        },
        /// An OpenID Connect provider
        #[serde(rename = "oidc")]
        Oidc {
            /// URL of the issuer
            #[serde(default, skip_serializing_if = "Option::is_none")]
            issuer: Option<String>,
        },
    }
}

open_tagged_enum! {
    /// Whose activity a row covers.
    #[derive(Debug, Clone, PartialEq)]
    pub enum AnalyticsActor {
        /// A person
        #[serde(rename = "user_actor")]
        UserActor(AnalyticsReportUserActor),
        /// A service account
        #[serde(rename = "service_account_actor")]
        ServiceAccountActor {
            /// ID of the service account
            service_account_id: String,
        },
        /// An identity from a cloud or identity provider
        #[serde(rename = "federated_actor")]
        FederatedActor {
            /// Who vouched for the identity
            provider: AnalyticsFederatedActorProvider,
            /// What the provider calls the identity
            #[serde(default, skip_serializing_if = "Option::is_none")]
            subject: Option<String>,
        },
        /// An API key
        #[serde(rename = "api_actor")]
        ApiActor {
            /// ID of the API key
            api_key_id: String,
        },
    }
}

open_string_enum! {
    /// Kind of identity to filter by.
    pub enum AnalyticsActorKind {
        /// An API key
        ApiActor = "api_actor",
        /// An identity from a cloud or identity provider
        FederatedActor = "federated_actor",
        /// A service account
        ServiceAccountActor = "service_account_actor",
        /// A person
        UserActor = "user_actor",
    }
}

open_string_enum! {
    /// What Claude was doing in Slack.
    pub enum AnalyticsClaudeTagCategory {
        /// `dm`
        Dm = "dm",
        /// `engaged`
        Engaged = "engaged",
        /// `monitoring`
        Monitoring = "monitoring",
        /// `proactive`
        Proactive = "proactive",
        /// `scheduled`
        Scheduled = "scheduled",
    }
}

open_string_enum! {
    /// Price tier by context size.
    pub enum AnalyticsContextWindow {
        /// Up to 200K tokens
        V0200k = "0-200k",
        /// Above 200K tokens
        V200k1M = "200k-1M",
    }
}

open_string_enum! {
    /// Region that inference ran in.
    pub enum AnalyticsInferenceGeo {
        /// `global`
        Global = "global",
        /// `us`
        Us = "us",
    }
}

open_string_enum! {
    /// Service tier that served the requests.
    pub enum AnalyticsServiceTier {
        /// Message Batches
        Batch = "batch",
        /// `flex`
        Flex = "flex",
        /// `flex_discount`
        FlexDiscount = "flex_discount",
        /// `priority`
        Priority = "priority",
        /// `priority_on_demand`
        PriorityOnDemand = "priority_on_demand",
        /// Normal speed
        Standard = "standard",
    }
}

open_string_enum! {
    /// Inference speed.
    pub enum AnalyticsSpeed {
        /// Faster output at a higher price
        Fast = "fast",
        /// Normal speed
        Standard = "standard",
    }
}

open_string_enum! {
    /// Kind of token.
    pub enum AnalyticsTokenType {
        /// `cache_creation.ephemeral_1h_input_tokens`
        CacheCreationEphemeral1hInputTokens = "cache_creation.ephemeral_1h_input_tokens",
        /// `cache_creation.ephemeral_5m_input_tokens`
        CacheCreationEphemeral5mInputTokens = "cache_creation.ephemeral_5m_input_tokens",
        /// `cache_read_input_tokens`
        CacheReadInputTokens = "cache_read_input_tokens",
        /// `output_tokens`
        OutputTokens = "output_tokens",
        /// `uncached_input_tokens`
        UncachedInputTokens = "uncached_input_tokens",
    }
}

response_struct! {
    /// Dimensions of a usage row. Those that were not asked for are `None`.
    pub struct AnalyticsUsageGroup {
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
            /// ID of the user profile
            user_profile_id: String,
            /// ID of the workspace
            workspace_id: String,
        }
    }
}

response_struct! {
    /// Tokens written to the prompt cache, by lifetime.
    pub struct AnalyticsCacheCreation {
        required {
            /// Tokens written with a one-hour lifetime
            ephemeral_1h_input_tokens: i64,
            /// Tokens written with a five-minute lifetime
            ephemeral_5m_input_tokens: i64,
        }
    }
}

response_struct! {
    /// Tool calls run by the server.
    pub struct AnalyticsServerToolUse {
        required {
            /// Web searches run by the server
            web_search_requests: i64,
        }
    }
}

response_struct! {
    /// Tokens of a row.
    pub struct AnalyticsUsageMetrics {
        required {
            /// Tokens written to the prompt cache, by lifetime
            cache_creation: AnalyticsCacheCreation,
            /// Tokens read from the prompt cache
            cache_read_input_tokens: i64,
            /// Output tokens
            output_tokens: i64,
            /// Tool calls run by the server
            server_tool_use: AnalyticsServerToolUse,
            /// All tokens together
            total_tokens: i64,
            /// Uncached input tokens
            uncached_input_tokens: i64,
        }
        optional {
            /// Number of requests
            requests: i64,
        }
    }
}

response_struct! {
    /// A row of usage.
    pub struct AnalyticsUsageItem {
        required {
            /// End of the period, excluded
            ending_at: Timestamp,
            /// The dimensions that this row stands for
            group: AnalyticsUsageGroup,
            /// Start of the period, included
            starting_at: Timestamp,
            /// Usage of this row
            usage: AnalyticsUsageMetrics,
        }
    }
}

response_struct! {
    /// A row in a usage bucket.
    pub struct AnalyticsUsageReportResult {
        required {
            /// Tokens written to the prompt cache, by lifetime
            cache_creation: AnalyticsCacheCreation,
            /// Tokens read from the prompt cache
            cache_read_input_tokens: i64,
            /// Output tokens
            output_tokens: i64,
            /// Tool calls run by the server
            server_tool_use: AnalyticsServerToolUse,
            /// Uncached input tokens
            uncached_input_tokens: i64,
        }
        optional {
            /// What Claude was doing in Slack
            claude_tag_category: AnalyticsClaudeTagCategory,
            /// ID of the Slack user
            claude_tag_user_id: String,
            /// Price tier by context size
            context_window: AnalyticsContextWindow,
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
        }
    }
}

response_struct! {
    /// Tokens in one time bucket.
    pub struct AnalyticsUsageReportBucket {
        required {
            /// End of the period, excluded
            ending_at: Timestamp,
            /// One row for each group. Empty without data
            results: Vec<AnalyticsUsageReportResult>,
            /// Start of the period, included
            starting_at: Timestamp,
        }
    }
}

response_struct! {
    /// The user that a row is about.
    pub struct AnalyticsUserActor {
        required {
            /// Whether the account is gone or no longer a member
            deleted: bool,
            /// ID of the user
            user_id: String,
        }
        optional {
            /// Email address. `None` for deleted accounts, service accounts and some past
            /// members
            email_address: String,
            /// Name
            name: String,
        }
    }
}

response_struct! {
    /// Tokens of one user.
    pub struct AnalyticsUserUsageItem {
        required {
            /// Who it is about
            actor: AnalyticsUserActor,
            /// Tokens written to the prompt cache, by lifetime
            cache_creation: AnalyticsCacheCreation,
            /// Tokens read from the prompt cache
            cache_read_input_tokens: i64,
            /// Output tokens
            output_tokens: i64,
            /// Tool calls run by the server
            server_tool_use: AnalyticsServerToolUse,
            /// All tokens together
            total_tokens: i64,
            /// Uncached input tokens
            uncached_input_tokens: i64,
        }
        optional {
            /// What Claude was doing in Slack
            claude_tag_category: AnalyticsClaudeTagCategory,
            /// ID of the Slack user
            claude_tag_user_id: String,
            /// Price tier by context size
            context_window: AnalyticsContextWindow,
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
        }
    }
}

open_string_enum! {
    /// Region to filter by.
    pub enum AnalyticsInferenceGeoFilter {
        /// `global`
        Global = "global",
        /// Members cannot have it
        NotAvailable = "not_available",
        /// `us`
        Us = "us",
    }
}

open_string_enum! {
    /// What to sort usage rows by.
    pub enum AnalyticsUsageOrderBy {
        /// `output_tokens`
        OutputTokens = "output_tokens",
        /// `requests`
        Requests = "requests",
        /// `time`
        Time = "time",
        /// `total_tokens`
        TotalTokens = "total_tokens",
        /// `uncached_input_tokens`
        UncachedInputTokens = "uncached_input_tokens",
    }
}

open_string_enum! {
    /// Dimension to break usage buckets down by.
    pub enum AnalyticsUsageReportGroupBy {
        /// `claude_tag_category`
        ClaudeTagCategory = "claude_tag_category",
        /// `claude_tag_user_id`
        ClaudeTagUserId = "claude_tag_user_id",
        /// `context_window`
        ContextWindow = "context_window",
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
    }
}

open_string_enum! {
    /// What to sort users by, in a usage report.
    pub enum AnalyticsUserUsageReportOrderBy {
        /// `output_tokens`
        OutputTokens = "output_tokens",
        /// `requests`
        Requests = "requests",
        /// `total_tokens`
        TotalTokens = "total_tokens",
        /// `uncached_input_tokens`
        UncachedInputTokens = "uncached_input_tokens",
    }
}

request_struct! {
    /// Filters and paging for a list of analytics usages.
    pub struct AnalyticsUsageListParams {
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
            order_by: AnalyticsUsageOrderBy,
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
    /// Filters and paging for a list of analytics usage reports.
    pub struct AnalyticsUsageReportListParams {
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
            group_by: Vec<AnalyticsUsageReportGroupBy>,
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
    /// Filters and paging for a list of analytics user usage reports.
    pub struct AnalyticsUserUsageReportListParams {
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
            group_by: Vec<AnalyticsUsageReportGroupBy>,
            /// Only these inference geos
            inference_geos: Vec<AnalyticsInferenceGeoFilter>,
            /// Page size
            limit: u32,
            /// Models
            models: Vec<String>,
            /// Sort direction
            order: SortOrder,
            /// What to sort by
            order_by: AnalyticsUserUsageReportOrderBy,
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

page_params!(AnalyticsUsageListParams, AnalyticsUsageReportListParams, AnalyticsUserUsageReportListParams; optional );
