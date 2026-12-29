//! Managed settings of Claude Code.

use crate::api::resource::page_params;
use crate::models::macros::{request_struct, response_struct};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

/// Whether everyone gets the same settings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum ClaudeCodeSettingsMode {
    /// The organization
    #[serde(rename = "organization")]
    Organization,
    /// Each RBAC group has its own
    #[serde(rename = "rbac_groups")]
    RbacGroups,
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

response_struct! {
    /// How managed settings are assigned.
    pub struct ClaudeCodeSettingsConfiguration {
        required {
            /// Whether everyone gets the same settings or each group its own
            mode: ClaudeCodeSettingsMode,
            /// IDs of the groups with settings, highest precedence first
            rbac_group_order: Vec<String>,
            /// Version of the order. Send it back when you change the order
            rbac_group_order_version: String,
        }
        optional {
            /// When the mode last changed
            mode_updated_at: Timestamp,
        }
    }
}

response_struct! {
    /// Settings of members without a group of their own.
    pub struct ClaudeCodeDefaultSettings {
        optional {
            /// The settings
            settings: HashMap<String, Value>,
            /// When it was last changed
            updated_at: Timestamp,
        }
    }
}

/// Whether a group still exists.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum ClaudeCodeRbacGroupStatus {
    /// In use
    #[serde(rename = "active")]
    Active,
    /// Deleted
    #[serde(rename = "deleted")]
    Deleted,
    /// Not known
    #[serde(rename = "unknown")]
    NotKnown,
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

response_struct! {
    /// Settings of an RBAC group.
    pub struct ClaudeCodeGroupSettings {
        required {
            /// When it was created
            created_at: Timestamp,
            /// ID of the RBAC group
            rbac_group_id: String,
            /// Whether the group still exists
            rbac_group_status: ClaudeCodeRbacGroupStatus,
            /// When it was last changed
            updated_at: Timestamp,
        }
        optional {
            /// The settings
            settings: HashMap<String, Value>,
        }
    }
}

response_struct! {
    /// A group that has settings, without the settings.
    pub struct ClaudeCodeGroupSettingsSummary {
        required {
            /// When it was created
            created_at: Timestamp,
            /// ID of the RBAC group
            rbac_group_id: String,
            /// Whether the group still exists
            rbac_group_status: ClaudeCodeRbacGroupStatus,
            /// When it was last changed
            updated_at: Timestamp,
        }
    }
}

response_struct! {
    /// Confirms that a Claude code group settings was deleted.
    pub struct DeletedClaudeCodeGroupSettings {
        required {
            /// ID of the RBAC group
            rbac_group_id: String,
        }
    }
}

request_struct! {
    /// Changes to a Claude code settings configuration. Fields left out keep their value.
    pub struct ClaudeCodeSettingsConfigurationUpdateRequest {
        optional {
            /// Whether everyone gets the same settings or each group its own
            mode: ClaudeCodeSettingsMode,
            /// IDs of the groups with settings, highest precedence first
            rbac_group_order: Vec<String>,
            /// Version of the order. Send it back when you change the order
            rbac_group_order_version: String,
        }
    }
}

request_struct! {
    /// Changes to a Claude code default settings. Fields left out keep their value.
    pub struct ClaudeCodeDefaultSettingsUpdateRequest {
        required {
            /// The settings
            settings: Option<HashMap<String, Value>>,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of Claude code group settingss.
    pub struct ClaudeCodeGroupSettingsListParams {
        optional {
            /// Page size
            limit: u32,
            /// Token from the previous page's `next_page`
            page: String,
        }
    }
}

request_struct! {
    /// Settings to give to a group.
    pub struct ClaudeCodeGroupSettingsSetRequest {
        required {
            /// The settings
            settings: HashMap<String, Value>,
        }
    }
}

page_params!(ClaudeCodeGroupSettingsListParams; optional ClaudeCodeGroupSettingsListParams);
