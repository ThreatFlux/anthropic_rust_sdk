//! Use of connectors.

use crate::api::resource::page_params;
use crate::models::common::SortOrder;
use crate::models::macros::{open_string_enum, request_struct, response_struct};
use jiff::civil::Date;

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

request_struct! {
    /// Filters and paging for a list about the use of connectors.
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

page_params!(AnalyticsConnectorListParams; optional AnalyticsConnectorListParams);
