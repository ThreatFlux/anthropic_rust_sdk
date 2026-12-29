//! Claude in Slack.

mod bundle;

pub use bundle::*;

use crate::api::resource::page_params;
use crate::models::macros::{request_struct, response_struct};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What Claude does while a Slack guest is in the channel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum ClaudeTagGuestPolicy {
    /// Allow it
    #[serde(rename = "allow")]
    Allow,
    /// Limit what Claude does
    #[serde(rename = "restrict")]
    Restrict,
    /// Only use what the channel has
    #[serde(rename = "channel_only")]
    ChannelOnly,
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

/// When Claude replies in a channel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum ClaudeTagReplyMode {
    /// Claude decides when to reply
    #[serde(rename = "automatic")]
    Automatic,
    /// Only when mentioned
    #[serde(rename = "mention_only")]
    MentionOnly,
    /// To every message
    #[serde(rename = "always_awake")]
    AlwaysAwake,
    /// In threads that it takes part in
    #[serde(rename = "thread")]
    Thread,
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

response_struct! {
    /// Settings of Claude in Slack.
    pub struct ClaudeTagSettings {
        optional {
            /// Whether it is switched on
            enabled: bool,
            /// ID of the environment that Claude works in
            environment_id: String,
            /// What Claude does while a Slack guest is in the channel
            guest_policy: ClaudeTagGuestPolicy,
            /// Instructions for Claude
            instructions: String,
            /// Model
            model: String,
            /// When Claude replies in the channel
            reply_mode: ClaudeTagReplyMode,
        }
    }
}

request_struct! {
    /// Slack's IDs of a channel.
    pub struct ClaudeTagSlackChannelIdentifiers {
        required {
            /// Slack's ID of the channel
            channel_id: String,
            /// ID of the workspace
            workspace_id: String,
        }
    }
}

/// Where a setting comes from.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum ClaudeTagSettingSource {
    /// A Slack channel
    #[serde(rename = "slack_channel")]
    SlackChannel {
        /// ID of the Slack channel
        slack_channel_id: String,
    },
    /// A Slack workspace
    #[serde(rename = "slack_workspace")]
    SlackWorkspace {
        /// ID of the Slack workspace
        slack_workspace_id: String,
    },
    /// The channel that this one belongs to
    #[serde(rename = "slack_parent_channel")]
    SlackParentChannel {
        /// ID of the Slack channel
        slack_channel_id: String,
    },
    /// The organization's setting for Slack
    #[serde(rename = "slack_default")]
    SlackDefault,
    /// The default
    #[serde(rename = "default")]
    Default,
    /// The same channel in another workspace
    #[serde(rename = "slack_grid_channel")]
    SlackGridChannel {
        /// Slack's own IDs
        slack: ClaudeTagSlackChannelIdentifiers,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

response_struct! {
    /// Where each setting comes from.
    pub struct ClaudeTagSettingSources {
        required {
            /// Instructions for Claude
            instructions: Vec<ClaudeTagSettingSource>,
        }
        optional {
            /// Whether it is switched on
            enabled: ClaudeTagSettingSource,
            /// ID of the environment that Claude works in
            environment_id: ClaudeTagSettingSource,
            /// What Claude does while a Slack guest is in the channel
            guest_policy: ClaudeTagSettingSource,
            /// Model
            model: ClaudeTagSettingSource,
            /// When Claude replies in the channel
            reply_mode: ClaudeTagSettingSource,
        }
    }
}

response_struct! {
    /// A Slack channel with settings of its own.
    pub struct ClaudeTagSlackChannel {
        required {
            /// ID
            id: String,
            /// When it was created
            created_at: Timestamp,
            /// The settings
            settings: ClaudeTagSettings,
            /// Slack's own IDs
            slack: ClaudeTagSlackChannelIdentifiers,
            /// Where each setting comes from
            sources: ClaudeTagSettingSources,
            /// When it was last changed
            updated_at: Timestamp,
        }
    }
}

response_struct! {
    /// Confirms that a Claude tag Slack channel was deleted.
    pub struct DeletedClaudeTagSlackChannel {
        required {
            /// ID
            id: String,
            /// ID of the Slack channel
            slack_channel_id: String,
        }
    }
}

response_struct! {
    /// Slack's ID of a workspace.
    pub struct ClaudeTagSlackWorkspaceIdentifiers {
        required {
            /// ID of the workspace
            workspace_id: String,
        }
    }
}

response_struct! {
    /// A Slack workspace that Claude is in.
    pub struct ClaudeTagSlackWorkspace {
        required {
            /// ID
            id: String,
            /// When it was created
            created_at: Timestamp,
            /// The settings
            settings: ClaudeTagSettings,
            /// Slack's own IDs
            slack: ClaudeTagSlackWorkspaceIdentifiers,
            /// Where each setting comes from
            sources: ClaudeTagSettingSources,
            /// When it was last changed
            updated_at: Timestamp,
        }
    }
}

request_struct! {
    /// Settings of Claude in Slack.
    pub struct ClaudeTagSettingsParams {
        optional {
            /// Whether it is switched on
            enabled: bool,
            /// ID of the environment that Claude works in
            environment_id: String,
            /// What Claude does while a Slack guest is in the channel
            guest_policy: ClaudeTagGuestPolicy,
            /// Instructions for Claude
            instructions: String,
            /// Model
            model: String,
            /// When Claude replies in the channel
            reply_mode: ClaudeTagReplyMode,
        }
    }
}

request_struct! {
    /// Changes to the settings of Claude in Slack. Fields left out keep their value.
    pub struct ClaudeTagSettingsUpdate {
        clearable {
            /// Whether it is switched on
            enabled: bool,
            /// ID of the environment that Claude works in
            environment_id: String,
            /// What Claude does while a Slack guest is in the channel
            guest_policy: ClaudeTagGuestPolicy,
            /// Instructions for Claude
            instructions: String,
            /// Model
            model: String,
            /// When Claude replies in the channel
            reply_mode: ClaudeTagReplyMode,
        }
    }
}

request_struct! {
    /// Settings for a new Claude tag Slack channel.
    pub struct ClaudeTagSlackChannelCreateRequest {
        required {
            /// Slack's own IDs
            slack: ClaudeTagSlackChannelIdentifiers,
        }
        optional {
            /// The settings
            settings: ClaudeTagSettingsParams,
        }
    }
}

request_struct! {
    /// Whether to include inherited settings.
    pub struct ClaudeTagSlackChannelGetParams {
        optional {
            /// Whether to include values that come from a broader level
            include_inherited: bool,
        }
    }
}

request_struct! {
    /// Changes to a Claude tag Slack channel. Fields left out keep their value.
    pub struct ClaudeTagSlackChannelUpdateRequest {
        required {
            /// The settings
            settings: ClaudeTagSettingsUpdate,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of Claude tag Slack channels.
    pub struct ClaudeTagSlackChannelListParams {
        required {
            /// ID of the Slack workspace
            slack_workspace_id: String,
        }
        optional {
            /// Whether to include values that come from a broader level
            include_inherited: bool,
            /// Page size
            limit: u32,
            /// Token from the previous page's `next_page`
            page: String,
            /// ID of the Slack channel
            slack_channel_id: String,
        }
    }
}

request_struct! {
    /// Whether to include inherited settings.
    pub struct ClaudeTagSlackWorkspaceGetParams {
        optional {
            /// Whether to include values that come from a broader level
            include_inherited: bool,
        }
    }
}

request_struct! {
    /// Changes to a Claude tag Slack workspace. Fields left out keep their value.
    pub struct ClaudeTagSlackWorkspaceUpdateRequest {
        required {
            /// The settings
            settings: ClaudeTagSettingsUpdate,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of Claude tag Slack workspaces.
    pub struct ClaudeTagSlackWorkspaceListParams {
        optional {
            /// Whether to include values that come from a broader level
            include_inherited: bool,
            /// Page size
            limit: u32,
            /// Token from the previous page's `next_page`
            page: String,
            /// ID of the Slack workspace
            slack_workspace_id: String,
        }
    }
}

page_params!(ClaudeTagSlackChannelListParams, ClaudeTagSlackWorkspaceListParams; optional ClaudeTagSlackWorkspaceListParams);
