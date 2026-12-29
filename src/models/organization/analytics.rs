//! Activity, usage and cost across the products.

use crate::api::resource::page_params;
use crate::models::common::SortOrder;
use crate::models::macros::{open_string_enum, request_struct, response_struct};
use jiff::civil::Date;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

response_struct! {
    /// Artifacts of one type created on a day.
    pub struct AnalyticsArtifactActivity {
        required {
            /// MIME type of the artifacts, or `other`
            artifact_type: String,
            artifacts_created_count: i64,
            distinct_user_count: i64,
            /// Whether the artifacts were ever shared
            is_shared: bool,
            published_artifacts_created_count: i64,
        }
        optional {
            /// Product that the activity was in
            product: String,
            /// ID of the RBAC group
            rbac_group_id: String,
            /// Name of the RBAC group. `None` when it was deleted
            rbac_group_name: String,
            /// ID of the user
            user_id: String,
        }
    }
}

response_struct! {
    /// Use of a connector in chats.
    pub struct AnalyticsConnectorChatMetrics {
        optional {
            distinct_conversation_connector_used_count: i64,
        }
    }
}

response_struct! {
    /// Use of a connector in Claude Code.
    pub struct AnalyticsConnectorClaudeCodeMetrics {
        optional {
            distinct_session_connector_used_count: i64,
        }
    }
}

response_struct! {
    /// Use of a connector in Cowork.
    pub struct AnalyticsConnectorCoworkMetrics {
        optional {
            distinct_session_connector_used_count: i64,
        }
    }
}

response_struct! {
    /// Use of a connector in one Office app.
    pub struct AnalyticsConnectorOfficeProductMetrics {
        optional {
            distinct_session_connector_used_count: i64,
        }
    }
}

response_struct! {
    /// Use of a connector in the Office apps.
    pub struct AnalyticsConnectorOfficeMetrics {
        required {
            excel: AnalyticsConnectorOfficeProductMetrics,
            outlook: AnalyticsConnectorOfficeProductMetrics,
            powerpoint: AnalyticsConnectorOfficeProductMetrics,
            word: AnalyticsConnectorOfficeProductMetrics,
        }
    }
}

response_struct! {
    /// Use of a connector in chats, by members who have chat and Cowork in one.
    pub struct AnalyticsConnectorChatCoworkUnifiedChatMetrics {
        optional {
            distinct_conversation_connector_used_count: i64,
        }
    }
}

response_struct! {
    /// Use of a connector in Cowork sessions, by members who have chat and Cowork in one.
    pub struct AnalyticsConnectorChatCoworkUnifiedSessionsMetrics {
        optional {
            distinct_session_connector_used_count: i64,
        }
    }
}

response_struct! {
    /// Use of a connector by members who have chat and Cowork in one.
    pub struct AnalyticsConnectorChatCoworkUnifiedMetrics {
        required {
            /// Use in chats
            chat: AnalyticsConnectorChatCoworkUnifiedChatMetrics,
            /// Use in Cowork sessions
            sessions: AnalyticsConnectorChatCoworkUnifiedSessionsMetrics,
        }
    }
}

response_struct! {
    /// Use of one connector.
    pub struct AnalyticsConnectorActivity {
        required {
            /// Use in chats
            chat_metrics: AnalyticsConnectorChatMetrics,
            /// Use in Claude Code
            claude_code_metrics: AnalyticsConnectorClaudeCodeMetrics,
            /// Name of the connector, or its ID
            connector_name: String,
            /// Use in Cowork
            cowork_metrics: AnalyticsConnectorCoworkMetrics,
            distinct_user_count: i64,
            /// Use in the Office apps
            office_metrics: AnalyticsConnectorOfficeMetrics,
        }
        optional {
            /// Name to show when `connector_name` is an ID
            connector_display_name: String,
            /// Users who signed in to the connector themselves
            individual_auth_distinct_user_count: i64,
            /// Users whose organization signed them in
            managed_auth_distinct_user_count: i64,
            /// Calls that only read
            read_call_count: i64,
            /// Calls that do not say whether they write
            unclassified_call_count: i64,
            /// Calls that can write
            write_call_count: i64,
            /// Use by members who have chat and Cowork in one
            chat_cowork_unified_metrics: AnalyticsConnectorChatCoworkUnifiedMetrics,
            /// Product that the activity was in
            product: String,
            /// ID of the RBAC group
            rbac_group_id: String,
            /// Name of the RBAC group. `None` when it was deleted
            rbac_group_name: String,
            /// ID of the user
            user_id: String,
        }
    }
}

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
            /// Email address. `None` without a verified one
            email_address: String,
            /// Name
            name: String,
        }
    }
}

/// Who vouched for a federated identity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum AnalyticsFederatedActorProvider {
    /// Amazon Web Services
    #[serde(rename = "aws")]
    Aws {
        /// ID of the AWS account
        account_id: String,
        /// ARN that signed the requests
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
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

/// Whose activity a row covers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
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
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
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
    /// Use of a plugin in Claude Code.
    pub struct AnalyticsPluginClaudeCodeMetrics {
        optional {
            distinct_session_plugin_used_count: i64,
        }
    }
}

response_struct! {
    /// Use of a plugin in Cowork.
    pub struct AnalyticsPluginCoworkMetrics {
        optional {
            distinct_session_plugin_used_count: i64,
        }
    }
}

response_struct! {
    /// Use of a plugin by members who have chat and Cowork in one.
    pub struct AnalyticsPluginChatCoworkUnifiedMetrics {
        optional {
            distinct_session_plugin_used_count: i64,
        }
    }
}

response_struct! {
    /// Use of one plugin.
    pub struct AnalyticsPluginActivity {
        required {
            /// Use in Claude Code
            claude_code_metrics: AnalyticsPluginClaudeCodeMetrics,
            /// Use in Cowork
            cowork_metrics: AnalyticsPluginCoworkMetrics,
            distinct_user_count: i64,
            invocation_count: i64,
            /// Name of the plugin
            plugin_name: String,
        }
        optional {
            install_count: i64,
            /// ID of the plugin, when it is the organization's own
            organization_plugin_id: String,
            /// ID of the plugin
            plugin_id: String,
            /// Name of the plugin and its marketplace
            qualified_plugin_name: String,
            /// Use by members who have chat and Cowork in one
            chat_cowork_unified_metrics: AnalyticsPluginChatCoworkUnifiedMetrics,
            /// Product that the activity was in
            product: String,
            /// ID of the RBAC group
            rbac_group_id: String,
            /// Name of the RBAC group. `None` when it was deleted
            rbac_group_name: String,
            /// ID of the user
            user_id: String,
        }
    }
}

response_struct! {
    /// The user who created a project.
    pub struct AnalyticsProjectCreatorActor {
        required {
            /// Email address. `None` without a verified one
            email_address: String,
            /// ID of the user
            user_id: String,
        }
    }
}

open_string_enum! {
    /// Whether a project is archived now.
    pub enum AnalyticsProjectStatus {
        /// In use
        Active = "active",
        /// `archived`
        Archived = "archived",
    }
}

response_struct! {
    /// Use of one project.
    pub struct AnalyticsProjectActivity {
        required {
            distinct_user_count: i64,
            message_count: i64,
            /// ID of the project
            project_id: String,
        }
        optional {
            /// Cost in cents at list price, as a decimal string
            attributed_list_price: String,
            /// When it was created
            created_at: Timestamp,
            /// Who created it
            created_by: AnalyticsProjectCreatorActor,
            /// Currency of the amounts
            currency: String,
            distinct_session_count: i64,
            /// Estimated part of the extra spend, in cents
            estimated_overage_spend: String,
            /// Name of the project
            project_name: String,
            /// Whether the project is archived now
            project_status: AnalyticsProjectStatus,
            /// Product that the activity was in
            product: String,
            /// ID of the RBAC group
            rbac_group_id: String,
            /// Name of the RBAC group. `None` when it was deleted
            rbac_group_name: String,
            /// ID of the user
            user_id: String,
        }
    }
}

response_struct! {
    /// Use of a skill in chats.
    pub struct AnalyticsSkillChatMetrics {
        optional {
            distinct_conversation_skill_used_count: i64,
        }
    }
}

response_struct! {
    /// Use of a skill in Claude Code.
    pub struct AnalyticsSkillClaudeCodeMetrics {
        optional {
            distinct_session_skill_used_count: i64,
        }
    }
}

response_struct! {
    /// Use of a skill in Cowork.
    pub struct AnalyticsSkillCoworkMetrics {
        optional {
            distinct_session_skill_used_count: i64,
        }
    }
}

response_struct! {
    /// Use of a skill in one Office app.
    pub struct AnalyticsSkillOfficeProductMetrics {
        optional {
            distinct_session_skill_used_count: i64,
        }
    }
}

response_struct! {
    /// Use of a skill in the Office apps.
    pub struct AnalyticsSkillOfficeMetrics {
        required {
            excel: AnalyticsSkillOfficeProductMetrics,
            outlook: AnalyticsSkillOfficeProductMetrics,
            powerpoint: AnalyticsSkillOfficeProductMetrics,
            word: AnalyticsSkillOfficeProductMetrics,
        }
    }
}

open_string_enum! {
    /// Who a skill is shared with.
    pub enum AnalyticsSkillShareStatus {
        /// The organization
        Organization = "organization",
        /// `private`
        Private = "private",
        /// `public`
        Public = "public",
    }
}

response_struct! {
    /// Use of a skill in chats, by members who have chat and Cowork in one.
    pub struct AnalyticsSkillChatCoworkUnifiedChatMetrics {
        optional {
            distinct_conversation_skill_used_count: i64,
        }
    }
}

response_struct! {
    /// Use of a skill in Cowork sessions, by members who have chat and Cowork in one.
    pub struct AnalyticsSkillChatCoworkUnifiedSessionsMetrics {
        optional {
            distinct_session_skill_used_count: i64,
        }
    }
}

response_struct! {
    /// Use of a skill by members who have chat and Cowork in one.
    pub struct AnalyticsSkillChatCoworkUnifiedMetrics {
        required {
            /// Use in chats
            chat: AnalyticsSkillChatCoworkUnifiedChatMetrics,
            /// Use in Cowork sessions
            sessions: AnalyticsSkillChatCoworkUnifiedSessionsMetrics,
        }
    }
}

response_struct! {
    /// Use of one skill.
    pub struct AnalyticsSkillActivity {
        required {
            /// Use in chats
            chat_metrics: AnalyticsSkillChatMetrics,
            /// Use in Claude Code
            claude_code_metrics: AnalyticsSkillClaudeCodeMetrics,
            /// Use in Cowork
            cowork_metrics: AnalyticsSkillCoworkMetrics,
            distinct_user_count: i64,
            /// Use in the Office apps
            office_metrics: AnalyticsSkillOfficeMetrics,
            /// Name of the skill, or its ID
            skill_name: String,
        }
        optional {
            /// Cost in cents at list price, as a decimal string
            attributed_list_price: String,
            /// Currency of the amounts
            currency: String,
            enable_count: i64,
            /// Estimated part of the extra spend, in cents
            estimated_overage_spend: String,
            invocation_count: i64,
            /// ID of the plugin
            plugin_id: String,
            /// Who the skill is shared with
            share_status: AnalyticsSkillShareStatus,
            /// Name to show when `skill_name` is an ID
            skill_display_name: String,
            /// Use by members who have chat and Cowork in one
            chat_cowork_unified_metrics: AnalyticsSkillChatCoworkUnifiedMetrics,
            /// Product that the activity was in
            product: String,
            /// ID of the RBAC group
            rbac_group_id: String,
            /// Name of the RBAC group. `None` when it was deleted
            rbac_group_name: String,
            /// ID of the user
            user_id: String,
        }
    }
}

response_struct! {
    /// Active users and seats on one day.
    pub struct AnalyticsSummary {
        required {
            cowork_daily_active_user_count: i64,
            cowork_monthly_active_user_count: i64,
            cowork_weekly_active_user_count: i64,
            daily_active_user_count: i64,
            /// End of the period, excluded
            ending_at: Timestamp,
            monthly_active_user_count: i64,
            /// Start of the period, included
            starting_at: Timestamp,
            weekly_active_user_count: i64,
        }
        optional {
            /// Seats assigned to members
            assigned_seat_count: i64,
            /// Percentage of seats in use on the day
            daily_adoption_rate: f64,
            /// Percentage of seats in use in the month
            monthly_adoption_rate: f64,
            /// Open invitations
            pending_invite_count: i64,
            /// Percentage of seats in use in the week
            weekly_adoption_rate: f64,
            chat_cowork_unified_daily_active_user_count: i64,
            chat_cowork_unified_monthly_active_user_count: i64,
            chat_cowork_unified_weekly_active_user_count: i64,
            chat_daily_active_user_count: i64,
            chat_monthly_active_user_count: i64,
            chat_weekly_active_user_count: i64,
            claude_code_daily_active_user_count: i64,
            claude_code_monthly_active_user_count: i64,
            claude_code_weekly_active_user_count: i64,
            claude_design_daily_active_user_count: i64,
            claude_design_monthly_active_user_count: i64,
            claude_design_weekly_active_user_count: i64,
            claude_tag_daily_active_user_count: i64,
            claude_tag_monthly_active_user_count: i64,
            claude_tag_weekly_active_user_count: i64,
            office_agent_daily_active_user_count: i64,
            office_agent_monthly_active_user_count: i64,
            office_agent_weekly_active_user_count: i64,
            science_daily_active_user_count: i64,
            /// Users with a Claude Science seat
            science_entitled_user_count: i64,
            science_monthly_active_user_count: i64,
            science_weekly_active_user_count: i64,
        }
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
            /// Email address. `None` without a verified one
            email_address: String,
            /// Name
            name: String,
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

response_struct! {
    /// A user's activity in chats.
    pub struct AnalyticsChatMetrics {
        required {
            connectors_used_count: i64,
            distinct_artifacts_created_count: i64,
            distinct_projects_created_count: i64,
            message_count: i64,
            shared_conversations_viewed_count: i64,
            thinking_message_count: i64,
        }
        optional {
            distinct_connectors_used_count: i64,
            distinct_conversation_count: i64,
            distinct_files_uploaded_count: i64,
            distinct_projects_used_count: i64,
            distinct_shared_artifacts_viewed_count: i64,
            distinct_skills_used_count: i64,
        }
    }
}

response_struct! {
    /// Lines of code added and removed.
    pub struct AnalyticsLinesOfCode {
        required {
            added_count: i64,
            removed_count: i64,
        }
    }
}

response_struct! {
    /// A user's sessions, commits, pull requests and lines in Claude Code.
    pub struct AnalyticsCoreCodeMetrics {
        required {
            artifacts_created_count: i64,
            commit_count: i64,
            /// Lines added and removed
            lines_of_code: AnalyticsLinesOfCode,
            pull_request_count: i64,
        }
        optional {
            distinct_session_count: i64,
        }
    }
}

response_struct! {
    /// How often a proposed edit was accepted and rejected.
    pub struct AnalyticsToolActionCounts {
        required {
            accepted_count: i64,
            rejected_count: i64,
        }
    }
}

response_struct! {
    /// Proposed edits in Claude Code, by tool.
    pub struct AnalyticsToolActions {
        required {
            edit_tool: AnalyticsToolActionCounts,
            multi_edit_tool: AnalyticsToolActionCounts,
            notebook_edit_tool: AnalyticsToolActionCounts,
            write_tool: AnalyticsToolActionCounts,
        }
    }
}

response_struct! {
    /// A user's activity in Claude Code.
    pub struct AnalyticsClaudeCodeMetrics {
        required {
            /// Sessions, commits, pull requests and lines of code
            core_metrics: AnalyticsCoreCodeMetrics,
            /// Proposed edits, accepted and rejected
            tool_actions: AnalyticsToolActions,
        }
    }
}

response_struct! {
    /// A user's activity in Cowork.
    pub struct AnalyticsCoworkMetrics {
        required {
            action_count: i64,
            artifacts_created_count: i64,
            connectors_used_count: i64,
            /// Turns of background agents
            dispatch_turn_count: i64,
            message_count: i64,
            skills_used_count: i64,
        }
        optional {
            distinct_connectors_used_count: i64,
            distinct_plugins_used_count: i64,
            distinct_session_count: i64,
            distinct_skills_used_count: i64,
            edit_tool_count: i64,
            file_edit_count: i64,
            multi_edit_tool_count: i64,
            notebook_edit_tool_count: i64,
            plugins_used_count: i64,
            sessions_with_file_edits_count: i64,
            write_tool_count: i64,
        }
    }
}

response_struct! {
    /// A user's activity in Claude Design.
    pub struct AnalyticsDesignMetrics {
        required {
            distinct_projects_created_count: i64,
            message_count: i64,
        }
        optional {
            distinct_projects_used_count: i64,
            distinct_session_count: i64,
        }
    }
}

response_struct! {
    /// A user's activity in one Office app.
    pub struct AnalyticsOfficeProductMetrics {
        required {
            connectors_used_count: i64,
            message_count: i64,
            skills_used_count: i64,
        }
        optional {
            distinct_connectors_used_count: i64,
            distinct_session_count: i64,
            distinct_skills_used_count: i64,
        }
    }
}

response_struct! {
    /// A user's activity in the Office apps.
    pub struct AnalyticsOfficeMetrics {
        required {
            excel: AnalyticsOfficeProductMetrics,
            outlook: AnalyticsOfficeProductMetrics,
            powerpoint: AnalyticsOfficeProductMetrics,
            word: AnalyticsOfficeProductMetrics,
        }
    }
}

response_struct! {
    /// A user's activity in Claude Science.
    pub struct AnalyticsScienceMetrics {
        required {
            delegation_count: i64,
            message_count: i64,
            remote_compute_job_count: i64,
            skills_used_count: i64,
        }
        optional {
            distinct_session_count: i64,
        }
    }
}

response_struct! {
    /// A user, by ID and email address.
    pub struct AnalyticsUser {
        required {
            /// ID
            id: String,
            /// Email address. `None` without a verified one
            email_address: String,
        }
    }
}

response_struct! {
    /// Activity in chats of a user who has chat and Cowork in one.
    pub struct AnalyticsChatCoworkUnifiedChatMetrics {
        required {
            connectors_used_count: i64,
            distinct_artifacts_created_count: i64,
            distinct_projects_created_count: i64,
            message_count: i64,
            shared_conversations_viewed_count: i64,
            thinking_message_count: i64,
        }
        optional {
            distinct_connectors_used_count: i64,
            distinct_conversation_count: i64,
            distinct_files_uploaded_count: i64,
            distinct_projects_used_count: i64,
            distinct_shared_artifacts_viewed_count: i64,
            distinct_skills_used_count: i64,
        }
    }
}

response_struct! {
    /// Activity in Cowork sessions of a user who has chat and Cowork in one.
    pub struct AnalyticsChatCoworkUnifiedSessionsMetrics {
        required {
            action_count: i64,
            artifacts_created_count: i64,
            connectors_used_count: i64,
            /// Turns of background agents
            dispatch_turn_count: i64,
            message_count: i64,
            skills_used_count: i64,
        }
        optional {
            distinct_connectors_used_count: i64,
            distinct_plugins_used_count: i64,
            distinct_session_count: i64,
            distinct_skills_used_count: i64,
            edit_tool_count: i64,
            file_edit_count: i64,
            multi_edit_tool_count: i64,
            notebook_edit_tool_count: i64,
            plugins_used_count: i64,
            sessions_with_file_edits_count: i64,
            write_tool_count: i64,
        }
    }
}

response_struct! {
    /// Activity of a user who has chat and Cowork in one.
    pub struct AnalyticsChatCoworkUnifiedMetrics {
        required {
            /// Use in chats
            chat: AnalyticsChatCoworkUnifiedChatMetrics,
            /// Use in Cowork sessions
            sessions: AnalyticsChatCoworkUnifiedSessionsMetrics,
        }
    }
}

response_struct! {
    /// A user's activity with Claude in Slack.
    pub struct AnalyticsClaudeTagMetrics {
        optional {
            /// Days with activity
            active_day_count: i64,
            active_message_count: i64,
        }
    }
}

response_struct! {
    /// Activity of one user across the products.
    pub struct AnalyticsUserActivity {
        required {
            /// Use in chats
            chat_metrics: AnalyticsChatMetrics,
            /// Use in Claude Code
            claude_code_metrics: AnalyticsClaudeCodeMetrics,
            /// Use in Cowork
            cowork_metrics: AnalyticsCoworkMetrics,
            /// Use in Claude Design
            design_metrics: AnalyticsDesignMetrics,
            /// Use in the Office apps
            office_metrics: AnalyticsOfficeMetrics,
            /// Use in Claude Science
            science_metrics: AnalyticsScienceMetrics,
            web_search_count: i64,
        }
        optional {
            claude_apps_tagged_request_count: i64,
            connector_file_download_count: i64,
            connector_file_upload_count: i64,
            distinct_user_count: i64,
            /// The user. `None` on rows over several users
            user: AnalyticsUser,
            /// Use by members who have chat and Cowork in one
            chat_cowork_unified_metrics: AnalyticsChatCoworkUnifiedMetrics,
            /// Use in Slack
            claude_tag_metrics: AnalyticsClaudeTagMetrics,
            /// Last day with activity in the period
            last_activity_date: Date,
            /// ID of the RBAC group
            rbac_group_id: String,
            /// Name of the RBAC group. `None` when it was deleted
            rbac_group_name: String,
        }
    }
}

response_struct! {
    /// Use of one project in chats.
    pub struct AnalyticsChatProjectActivity {
        required {
            distinct_user_count: i64,
            message_count: i64,
            /// ID of the project
            project_id: String,
            /// Name of the project
            project_name: String,
        }
        optional {
            /// When it was created
            created_at: Timestamp,
            /// Who created it
            created_by: AnalyticsUser,
            distinct_conversation_count: i64,
            /// ID of the RBAC group
            rbac_group_id: String,
            /// Name of the RBAC group. `None` when it was deleted
            rbac_group_name: String,
            /// ID of the user
            user_id: String,
        }
    }
}

open_string_enum! {
    /// Dimension to break artifact rows down by.
    pub enum AnalyticsArtifactGroupBy {
        /// `product`
        Product = "product",
        /// `rbac_group_id`
        RbacGroupId = "rbac_group_id",
        /// `user_id`
        UserId = "user_id",
    }
}

open_string_enum! {
    /// Dimension to break connector rows down by.
    pub enum AnalyticsConnectorGroupBy {
        /// `product`
        Product = "product",
        /// `rbac_group_id`
        RbacGroupId = "rbac_group_id",
        /// `user_id`
        UserId = "user_id",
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
    /// Product to filter cost and usage rows by.
    pub enum AnalyticsProduct {
        /// `chat`
        Chat = "chat",
        /// `chat_cowork_unified`
        ChatCoworkUnified = "chat_cowork_unified",
        /// `claude_code`
        ClaudeCode = "claude_code",
        /// `claude_console`
        ClaudeConsole = "claude_console",
        /// `claude_design`
        ClaudeDesign = "claude_design",
        /// `claude_in_chrome`
        ClaudeInChrome = "claude_in_chrome",
        /// `claude_meetings`
        ClaudeMeetings = "claude_meetings",
        /// `claude_tag`
        ClaudeTag = "claude_tag",
        /// `cowork`
        Cowork = "cowork",
        /// `managed_agents_api`
        ManagedAgentsApi = "managed_agents_api",
        /// `message_batches_api`
        MessageBatchesApi = "message_batches_api",
        /// `messages_api`
        MessagesApi = "messages_api",
        /// `office_agent`
        OfficeAgent = "office_agent",
        /// `science`
        Science = "science",
    }
}

request_struct! {
    /// Tag values to filter by. Values of one key are alternatives.
    pub struct AnalyticsTagFilter {
        optional {
            /// Tags of the claude.ai apps, by key
            claude_apps: HashMap<String, Vec<String>>,
            /// Tags of claude.ai projects, by key
            claude_project: HashMap<String, Vec<String>>,
        }
    }
}

open_string_enum! {
    /// Length of a time bucket.
    pub enum AnalyticsBucketWidth {
        /// One day
        V1d = "1d",
        /// One hour
        V1h = "1h",
        /// One minute
        V1m = "1m",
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
    /// Product to filter reports by.
    pub enum AnalyticsReportProduct {
        /// `chat`
        Chat = "chat",
        /// `chat_cowork_unified`
        ChatCoworkUnified = "chat_cowork_unified",
        /// `claude-tag`
        ClaudeTag = "claude-tag",
        /// `claude_code`
        ClaudeCode = "claude_code",
        /// `claude_design`
        ClaudeDesign = "claude_design",
        /// `claude_in_chrome`
        ClaudeInChrome = "claude_in_chrome",
        /// `claude_meetings`
        ClaudeMeetings = "claude_meetings",
        /// `cowork`
        Cowork = "cowork",
        /// `office_agent`
        OfficeAgent = "office_agent",
        /// `science`
        Science = "science",
    }
}

open_string_enum! {
    /// Dimension to break plugin rows down by.
    pub enum AnalyticsPluginGroupBy {
        /// `product`
        Product = "product",
        /// `rbac_group_id`
        RbacGroupId = "rbac_group_id",
        /// `user_id`
        UserId = "user_id",
    }
}

open_string_enum! {
    /// Dimension to break project rows down by.
    pub enum AnalyticsProjectGroupBy {
        /// `rbac_group_id`
        RbacGroupId = "rbac_group_id",
        /// `user_id`
        UserId = "user_id",
    }
}

open_string_enum! {
    /// Dimension to break skill rows down by.
    pub enum AnalyticsSkillGroupBy {
        /// `product`
        Product = "product",
        /// `rbac_group_id`
        RbacGroupId = "rbac_group_id",
        /// `user_id`
        UserId = "user_id",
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
    /// What to sort users by, in a cost report.
    pub enum AnalyticsUserCostReportOrderBy {
        /// An amount
        Amount = "amount",
        /// `list_amount`
        ListAmount = "list_amount",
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

open_string_enum! {
    /// Dimension to break user rows down by.
    pub enum AnalyticsUserGroupBy {
        /// `rbac_group_id`
        RbacGroupId = "rbac_group_id",
    }
}

open_string_enum! {
    /// Dimension to break rows of chat projects down by.
    pub enum AnalyticsChatProjectGroupBy {
        /// `rbac_group_id`
        RbacGroupId = "rbac_group_id",
        /// `user_id`
        UserId = "user_id",
    }
}

request_struct! {
    /// Filters and paging for a list of analytics artifacts.
    pub struct AnalyticsArtifactListParams {
        required {
            /// A single day, in UTC
            date: Date,
        }
        optional {
            /// Filters as `dimension:value`. Values of one dimension are alternatives
            filter: Vec<String>,
            /// Dimensions to break the rows down by
            group_by: Vec<AnalyticsArtifactGroupBy>,
            /// Page size
            limit: u32,
            /// Token from the previous page's `next_page`
            page: String,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of analytics connectors.
    pub struct AnalyticsConnectorListParams {
        optional {
            /// A single day, in UTC
            date: Date,
            /// Day after the last one of the range, in UTC
            ending_date: Date,
            /// Filters as `dimension:value`. Values of one dimension are alternatives
            filter: Vec<String>,
            /// Dimensions to break the rows down by
            group_by: Vec<AnalyticsConnectorGroupBy>,
            /// Page size
            limit: u32,
            /// Sort direction
            order: SortOrder,
            /// What to sort by
            order_by: String,
            /// Token from the previous page's `next_page`
            page: String,
            /// First day of a range, in UTC
            starting_date: Date,
        }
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
            /// Only these Claude tag users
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
            /// Only these Claude tag users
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
    /// Filters and paging for a list of analytics plugins.
    pub struct AnalyticsPluginListParams {
        optional {
            /// A single day, in UTC
            date: Date,
            /// Day after the last one of the range, in UTC
            ending_date: Date,
            /// Filters as `dimension:value`. Values of one dimension are alternatives
            filter: Vec<String>,
            /// Dimensions to break the rows down by
            group_by: Vec<AnalyticsPluginGroupBy>,
            /// Page size
            limit: u32,
            /// Sort direction
            order: SortOrder,
            /// What to sort by
            order_by: String,
            /// Token from the previous page's `next_page`
            page: String,
            /// First day of a range, in UTC
            starting_date: Date,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of analytics projects.
    pub struct AnalyticsProjectListParams {
        optional {
            /// A single day, in UTC
            date: Date,
            /// Day after the last one of the range, in UTC
            ending_date: Date,
            /// Filters as `dimension:value`. Values of one dimension are alternatives
            filter: Vec<String>,
            /// Dimensions to break the rows down by
            group_by: Vec<AnalyticsProjectGroupBy>,
            /// Page size
            limit: u32,
            /// Sort direction
            order: SortOrder,
            /// What to sort by
            order_by: String,
            /// Token from the previous page's `next_page`
            page: String,
            /// First day of a range, in UTC
            starting_date: Date,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of analytics skills.
    pub struct AnalyticsSkillListParams {
        optional {
            /// A single day, in UTC
            date: Date,
            /// Day after the last one of the range, in UTC
            ending_date: Date,
            /// Filters as `dimension:value`. Values of one dimension are alternatives
            filter: Vec<String>,
            /// Dimensions to break the rows down by
            group_by: Vec<AnalyticsSkillGroupBy>,
            /// Page size
            limit: u32,
            /// Sort direction
            order: SortOrder,
            /// What to sort by
            order_by: String,
            /// Token from the previous page's `next_page`
            page: String,
            /// First day of a range, in UTC
            starting_date: Date,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of analytics summaries.
    pub struct AnalyticsSummaryListParams {
        required {
            /// First day of a range, in UTC
            starting_date: Date,
        }
        optional {
            /// Day after the last one of the range, in UTC
            ending_date: Date,
            /// Filters as `dimension:value`. Values of one dimension are alternatives
            filter: Vec<String>,
            /// Page size
            limit: u32,
            /// Token from the previous page's `next_page`
            page: String,
        }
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
            /// Only these Claude tag users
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
            /// Only these Claude tag users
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
            /// Only these Claude tag users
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
            /// Only these Claude tag users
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

request_struct! {
    /// Filters and paging for a list of analytics users.
    pub struct AnalyticsUserListParams {
        optional {
            /// A single day, in UTC
            date: Date,
            /// Day after the last one of the range, in UTC
            ending_date: Date,
            /// Filters as `dimension:value`. Values of one dimension are alternatives
            filter: Vec<String>,
            /// Dimensions to break the rows down by
            group_by: Vec<AnalyticsUserGroupBy>,
            /// Page size
            limit: u32,
            /// Sort direction
            order: SortOrder,
            /// What to sort by
            order_by: String,
            /// Token from the previous page's `next_page`
            page: String,
            /// First day of a range, in UTC
            starting_date: Date,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of analytics chat projects.
    pub struct AnalyticsChatProjectListParams {
        optional {
            /// A single day, in UTC
            date: Date,
            /// Day after the last one of the range, in UTC
            ending_date: Date,
            /// Filters as `dimension:value`. Values of one dimension are alternatives
            filter: Vec<String>,
            /// Dimensions to break the rows down by
            group_by: Vec<AnalyticsChatProjectGroupBy>,
            /// Page size
            limit: u32,
            /// Sort direction
            order: SortOrder,
            /// What to sort by
            order_by: String,
            /// Token from the previous page's `next_page`
            page: String,
            /// First day of a range, in UTC
            starting_date: Date,
        }
    }
}

page_params!(AnalyticsArtifactListParams, AnalyticsChatProjectListParams, AnalyticsConnectorListParams, AnalyticsCostListParams, AnalyticsCostReportListParams, AnalyticsPluginListParams, AnalyticsProjectListParams, AnalyticsSkillListParams, AnalyticsSummaryListParams, AnalyticsUsageListParams, AnalyticsUsageReportListParams, AnalyticsUserCostReportListParams, AnalyticsUserListParams, AnalyticsUserUsageReportListParams; optional AnalyticsChatProjectListParams, AnalyticsConnectorListParams, AnalyticsPluginListParams, AnalyticsProjectListParams, AnalyticsSkillListParams, AnalyticsUserListParams);
