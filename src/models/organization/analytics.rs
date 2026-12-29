//! Activity, usage and cost across the products.

mod connector;
mod cost;
mod extension;
mod usage;

pub use connector::*;
pub use cost::*;
pub use extension::*;
pub use usage::*;

use crate::api::resource::page_params;
use crate::models::common::SortOrder;
use crate::models::macros::{open_string_enum, request_struct, response_struct};
use jiff::civil::Date;
use jiff::Timestamp;
use std::collections::HashMap;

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

page_params!(AnalyticsChatProjectListParams, AnalyticsSummaryListParams, AnalyticsUserListParams; optional AnalyticsChatProjectListParams, AnalyticsUserListParams);
