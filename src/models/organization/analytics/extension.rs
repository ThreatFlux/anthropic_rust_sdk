//! Use of artifacts, plugins, projects and skills.

use crate::api::resource::page_params;
use crate::models::common::SortOrder;
use crate::models::macros::{open_string_enum, request_struct, response_struct};
use jiff::civil::Date;
use jiff::Timestamp;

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
            /// Same as `qualified_plugin_name` for now, not the plugin's ID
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
            /// Email address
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

request_struct! {
    /// Filters and paging for a list of created artifacts.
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
    /// Filters and paging for a list about the use of plugins.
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
    /// Filters and paging for a list about the use of projects.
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
    /// Filters and paging for a list about the use of skills.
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

page_params!(AnalyticsArtifactListParams, AnalyticsPluginListParams, AnalyticsProjectListParams, AnalyticsSkillListParams; optional AnalyticsPluginListParams, AnalyticsProjectListParams, AnalyticsSkillListParams);
