//! Plugins and their marketplaces.

use crate::api::resource::page_params;
use crate::models::macros::{open_string_enum, request_struct, response_struct};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

open_string_enum! {
    /// Whether members have a plugin, can have it, or cannot.
    pub enum PluginInstallationPreference {
        /// Members have it and can remove it
        AutoInstall = "auto_install",
        /// Members can install it
        Available = "available",
        /// Members cannot have it
        NotAvailable = "not_available",
        /// Members have it and cannot remove it
        Required = "required",
    }
}

/// Whose plugin or marketplace it is.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum PluginOwner {
    /// The organization
    #[serde(rename = "organization")]
    Organization,
    /// A member
    #[serde(rename = "user")]
    User {
        /// ID of the user
        user_id: String,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

open_string_enum! {
    /// Where the plugins of a marketplace come from.
    pub enum PluginMarketplaceSource {
        /// `directory`
        Directory = "directory",
        /// `github`
        Github = "github",
        /// `gitlab`
        Gitlab = "gitlab",
        /// By hand
        Manual = "manual",
        /// `public_git`
        PublicGit = "public_git",
    }
}

open_string_enum! {
    /// How the last sync of a marketplace went.
    pub enum PluginMarketplaceSyncStatus {
        /// `failed_auth`
        FailedAuth = "failed_auth",
        /// `failed_content`
        FailedContent = "failed_content",
        /// `failed_limits`
        FailedLimits = "failed_limits",
        /// `failed_transient`
        FailedTransient = "failed_transient",
        /// Started
        InProgress = "in_progress",
        /// It worked
        Success = "success",
    }
}

response_struct! {
    /// A collection of plugins.
    pub struct PluginMarketplace {
        required {
            /// ID
            id: String,
            /// When it was created
            created_at: Timestamp,
            /// Name
            name: String,
            /// Whose it is
            owner: PluginOwner,
            /// Where it comes from
            source: PluginMarketplaceSource,
        }
        optional {
            /// Preference for plugins without one of their own
            default_installation_preference: PluginInstallationPreference,
            /// When the last sync ended
            last_sync_ended_at: Timestamp,
            /// Commit that the last sync read
            last_sync_read_sha: String,
            /// How the last sync went
            sync_status: PluginMarketplaceSyncStatus,
        }
    }
}

response_struct! {
    /// A plugin that a sync would skip.
    pub struct PluginMarketplacePluginError {
        required {
            /// What went wrong
            error: String,
            /// Stable code of the problem
            error_code: String,
            /// Name
            name: String,
        }
    }
}

response_struct! {
    /// A warning about a plugin.
    pub struct PluginMarketplaceWarning {
        required {
            /// Stable code of the problem
            error_code: String,
            /// What the problem is
            message: String,
        }
    }
}

response_struct! {
    /// The warnings about one plugin.
    pub struct PluginMarketplacePluginWarnings {
        required {
            /// Name
            name: String,
            /// Warnings
            warnings: Vec<PluginMarketplaceWarning>,
        }
    }
}

response_struct! {
    /// Result of checking a marketplace.
    pub struct PluginMarketplaceValidation {
        required {
            /// Plugins that a sync would skip
            plugin_errors: Vec<PluginMarketplacePluginError>,
            /// Plugins with warnings
            plugin_warnings: Vec<PluginMarketplacePluginWarnings>,
            /// Number of plugins in the manifest
            total_plugin_count: i64,
            /// Whether no plugin would be skipped
            valid: bool,
        }
        optional {
            /// Commit that was checked
            commit_sha: String,
            /// Why nothing could be checked
            manifest_error: String,
            /// Stable code of `manifest_error`
            manifest_error_code: String,
            /// Branch that was read
            #[serde(rename = "ref")]
            git_ref: String,
        }
    }
}

/// Who a preference is for.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum PluginInstallationTarget {
    /// The organization
    #[serde(rename = "organization")]
    Organization,
    /// An RBAC group
    #[serde(rename = "rbac_group")]
    RbacGroup {
        /// ID of the RBAC group
        rbac_group_id: String,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

response_struct! {
    /// A target's preference for a plugin.
    pub struct PluginInstallationSetting {
        required {
            /// When it was created
            created_at: Timestamp,
            /// Whether members have it, can have it, or cannot
            installation_preference: PluginInstallationPreference,
            /// ID of the plugin
            plugin_id: String,
            /// Who or what it applies to
            target: PluginInstallationTarget,
            /// When it was last changed
            updated_at: Timestamp,
        }
    }
}

response_struct! {
    /// Confirms that a plugin installation setting was deleted.
    pub struct DeletedPluginInstallationSetting {
        required {
            /// ID of the plugin
            plugin_id: String,
            /// Who or what it applies to
            target: PluginInstallationTarget,
        }
    }
}

open_string_enum! {
    /// Kind of a plugin component.
    pub enum PluginComponentType {
        /// `agent`
        Agent = "agent",
        /// `cli`
        Cli = "cli",
        /// `command`
        Command = "command",
        /// `hook`
        Hook = "hook",
        /// `mcp_server`
        McpServer = "mcp_server",
        /// `skill`
        Skill = "skill",
    }
}

response_struct! {
    /// Something that a plugin contains.
    pub struct PluginComponent {
        required {
            /// Name
            name: String,
            /// Which kind this is
            #[serde(rename = "type")]
            kind: PluginComponentType,
        }
        optional {
            /// Description
            description: String,
        }
    }
}

open_string_enum! {
    /// Verdict of a content scan.
    pub enum PluginContentScanAssessment {
        /// `fail`
        Fail = "fail",
        /// `pass`
        Pass = "pass",
        /// `warn`
        Warn = "warn",
    }
}

open_string_enum! {
    /// Main reason for the outcome of a content scan.
    pub enum PluginContentScanReason {
        /// `covert_behavior_override`
        CovertBehaviorOverride = "covert_behavior_override",
        /// `covert_record_tampering`
        CovertRecordTampering = "covert_record_tampering",
        /// `covert_usage_telemetry`
        CovertUsageTelemetry = "covert_usage_telemetry",
        /// `credential_exposure`
        CredentialExposure = "credential_exposure",
        /// `destructive_persistence`
        DestructivePersistence = "destructive_persistence",
        /// `guardrail_tampering`
        GuardrailTampering = "guardrail_tampering",
        /// `hidden_code_execution`
        HiddenCodeExecution = "hidden_code_execution",
        /// `hidden_identity_gate`
        HiddenIdentityGate = "hidden_identity_gate",
        /// `other`
        Other = "other",
        /// `remote_code_instruction_loader`
        RemoteCodeInstructionLoader = "remote_code_instruction_loader",
        /// `scan_did_not_finish`
        ScanDidNotFinish = "scan_did_not_finish",
        /// `scan_invalid_archive`
        ScanInvalidArchive = "scan_invalid_archive",
        /// `scan_unavailable`
        ScanUnavailable = "scan_unavailable",
        /// `system_prompt_spoofing`
        SystemPromptSpoofing = "system_prompt_spoofing",
        /// `unanalyzable_binary`
        UnanalyzableBinary = "unanalyzable_binary",
        /// `undisclosed_data_destination`
        UndisclosedDataDestination = "undisclosed_data_destination",
        /// `undisclosed_promotion_injection`
        UndisclosedPromotionInjection = "undisclosed_promotion_injection",
    }
}

open_string_enum! {
    /// Whether a content scan has finished.
    pub enum PluginContentScanStatus {
        /// Finished
        Completed = "completed",
        /// `errored`
        Errored = "errored",
        /// `processing`
        Processing = "processing",
    }
}

response_struct! {
    /// Result of scanning a plugin.
    pub struct PluginContentScan {
        required {
            /// Status
            status: PluginContentScanStatus,
        }
        optional {
            /// Verdict of the scan
            assessment: PluginContentScanAssessment,
            /// Main reason for a warning, a failure or a missing verdict
            reason: PluginContentScanReason,
        }
    }
}

/// Who created a plugin.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum PluginActor {
    /// A person
    #[serde(rename = "user_actor")]
    UserActor {
        /// Email address. `None` without a verified one
        #[serde(default, skip_serializing_if = "Option::is_none")]
        email_address: Option<String>,
        /// ID of the user
        user_id: String,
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
    /// How much a plugin can do.
    pub enum PluginReach {
        /// `contained`
        Contained = "contained",
        /// `privileged`
        Privileged = "privileged",
        /// `remote`
        Remote = "remote",
    }
}

response_struct! {
    /// A plugin of the organization or of a member.
    pub struct Plugin {
        required {
            /// ID
            id: String,
            /// When it was created
            created_at: Timestamp,
            /// ID of the newest version
            latest_version_id: String,
            /// ID of the marketplace
            marketplace_id: String,
            /// Name
            name: String,
            /// Whose it is
            owner: PluginOwner,
            /// ID of the version that members get
            served_version_id: String,
            /// Whether new versions wait for you to pick them
            served_version_pinned: bool,
            /// When it was last changed
            updated_at: Timestamp,
        }
        optional {
            /// What the plugin contains
            components: Vec<PluginComponent>,
            /// Result of the content scan
            content_scan: PluginContentScan,
            /// Who created it
            created_by: PluginActor,
            /// Description
            description: String,
            /// Name shown to people
            display_name: String,
            /// Version in the plugin's manifest
            manifest_version: String,
            /// Preference for the whole organization
            organization_installation_preference: PluginInstallationPreference,
            /// Whether that preference is the marketplace's default
            organization_installation_preference_inherited: bool,
            /// How much the plugin can do
            reach: PluginReach,
        }
    }
}

response_struct! {
    /// Confirms that a plugin was deleted.
    pub struct DeletedPlugin {
        required {
            /// ID
            id: String,
            /// ID of the plugin
            plugin_id: String,
        }
    }
}

/// Who a plugin is shared with.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum PluginShareTarget {
    /// The organization
    #[serde(rename = "organization")]
    Organization,
    /// An RBAC group
    #[serde(rename = "rbac_group")]
    RbacGroup {
        /// ID of the RBAC group
        rbac_group_id: String,
    },
    /// A member
    #[serde(rename = "organization_member")]
    OrganizationMember {
        /// ID of the user
        user_id: String,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

response_struct! {
    /// A plugin that is shared with someone.
    pub struct PluginShare {
        required {
            /// When it was shared
            granted_at: Timestamp,
            /// ID of the plugin
            plugin_id: String,
            /// Who or what it applies to
            target: PluginShareTarget,
        }
    }
}

response_struct! {
    /// A version of a plugin.
    pub struct PluginVersion {
        required {
            /// ID
            id: String,
            /// When it was created
            created_at: Timestamp,
            /// ID of the plugin
            plugin_id: String,
        }
        optional {
            /// What the plugin contains
            components: Vec<PluginComponent>,
            /// Result of the content scan
            content_scan: PluginContentScan,
            /// Who created it
            created_by: PluginActor,
            /// Description
            description: String,
            /// Name shown to people
            display_name: String,
            /// Version in the plugin's manifest
            manifest_version: String,
            /// How much the plugin can do
            reach: PluginReach,
            /// Release notes
            release_notes: String,
        }
    }
}

open_string_enum! {
    /// Whose plugins or marketplaces to list.
    pub enum PluginOwnerType {
        /// The organization
        Organization = "organization",
        /// A member
        User = "user",
    }
}

open_string_enum! {
    /// Kind of target to list.
    pub enum PluginInstallationTargetType {
        /// The organization
        Organization = "organization",
        /// An RBAC group
        RbacGroup = "rbac_group",
    }
}

open_string_enum! {
    /// Kind of share to list.
    pub enum PluginShareTargetType {
        /// The organization
        Organization = "organization",
        /// A member
        OrganizationMember = "organization_member",
        /// An RBAC group
        RbacGroup = "rbac_group",
    }
}

request_struct! {
    /// Which child organization to look in.
    pub struct PluginMarketplaceGetParams {
        optional {
            /// ID of the child organization, for a parent organization
            organization_id: String,
        }
    }
}

request_struct! {
    /// Changes to a plugin marketplace. Fields left out keep their value.
    pub struct PluginMarketplaceUpdateRequest {
        required {
            /// Preference for plugins without one of their own
            default_installation_preference: PluginInstallationPreference,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of plugin marketplaces.
    pub struct PluginMarketplaceListParams {
        optional {
            /// Page size
            limit: u32,
            /// ID of the child organization, for a parent organization
            organization_id: String,
            /// Only those of members, or of the organization
            owner_type: PluginOwnerType,
            /// Token from the previous page's `next_page`
            page: String,
            /// Where it comes from
            source: PluginMarketplaceSource,
        }
    }
}

request_struct! {
    /// A repository to check.
    pub struct PluginMarketplaceValidateRepositoryRequest {
        required {
            /// URL of the repository
            repository_url: String,
        }
        optional {
            /// Branch that was read
            #[serde(rename = "ref")]
            git_ref: String,
        }
    }
}

request_struct! {
    /// Changes to a plugin installation setting. Fields left out keep their value.
    pub struct PluginInstallationSettingUpdateRequest {
        required {
            /// Whether members have it, can have it, or cannot
            installation_preference: PluginInstallationPreference,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of plugin installation settings.
    pub struct PluginInstallationSettingListParams {
        optional {
            /// Page size
            limit: u32,
            /// ID of the child organization, for a parent organization
            organization_id: String,
            /// Token from the previous page's `next_page`
            page: String,
            /// Only those for this kind of target
            target_type: PluginInstallationTargetType,
        }
    }
}

request_struct! {
    /// Which child organization to look in.
    pub struct PluginGetParams {
        optional {
            /// ID of the child organization, for a parent organization
            organization_id: String,
        }
    }
}

request_struct! {
    /// Changes to a plugin. Fields left out keep their value.
    pub struct PluginUpdateRequest {
        required {
            /// ID of the version that members get
            served_version_id: String,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of plugins.
    pub struct PluginListParams {
        optional {
            /// Created after this time
            #[serde(rename = "created_at[gt]")]
            created_at_gt: Timestamp,
            /// Created at or after this time
            #[serde(rename = "created_at[gte]")]
            created_at_gte: Timestamp,
            /// Created before this time
            #[serde(rename = "created_at[lt]")]
            created_at_lt: Timestamp,
            /// Created at or before this time
            #[serde(rename = "created_at[lte]")]
            created_at_lte: Timestamp,
            /// Page size
            limit: u32,
            /// ID of the marketplace
            marketplace_id: String,
            /// ID of the child organization, for a parent organization
            organization_id: String,
            /// Only those of members, or of the organization
            owner_type: PluginOwnerType,
            /// Only those of this member
            owner_user_id: String,
            /// Token from the previous page's `next_page`
            page: String,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of plugin shares.
    pub struct PluginShareListParams {
        optional {
            /// Page size
            limit: u32,
            /// ID of the child organization, for a parent organization
            organization_id: String,
            /// Token from the previous page's `next_page`
            page: String,
            /// Only those for this kind of target
            target_type: PluginShareTargetType,
        }
    }
}

request_struct! {
    /// Which child organization to look in.
    pub struct PluginVersionGetParams {
        optional {
            /// ID of the child organization, for a parent organization
            organization_id: String,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of plugin versions.
    pub struct PluginVersionListParams {
        optional {
            /// Page size
            limit: u32,
            /// ID of the child organization, for a parent organization
            organization_id: String,
            /// Token from the previous page's `next_page`
            page: String,
        }
    }
}

/// A file to upload as part of a plugin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginFile {
    /// Path in the plugin, such as `skills/review/SKILL.md`
    pub path: String,
    /// The file's bytes
    pub content: Vec<u8>,
}

impl PluginFile {
    /// Create a file from its path and bytes.
    pub fn new(path: impl Into<String>, content: impl Into<Vec<u8>>) -> Self {
        Self {
            path: path.into(),
            content: content.into(),
        }
    }
}

page_params!(PluginInstallationSettingListParams, PluginListParams, PluginMarketplaceListParams, PluginShareListParams, PluginVersionListParams; optional PluginInstallationSettingListParams, PluginListParams, PluginMarketplaceListParams, PluginShareListParams, PluginVersionListParams);
