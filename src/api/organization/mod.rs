//! Organization endpoints that take an Admin API key.
//!
//! [`AdminApi`](crate::api::AdminApi) hands out the clients.

pub mod academy;
pub mod analytics;
pub mod claude_code;
pub mod claude_tag;
pub mod compliance_settings;
pub mod connectors;
pub mod external_keys;
pub mod external_storage;
pub mod google_data_controls;
pub mod ip_allowlist;
pub mod plugins;
pub mod project_tags;
pub mod rate_limits;
pub mod rbac;
pub mod spend_limits;
pub mod telemetry_destinations;
pub mod webhook_endpoints;

pub use academy::AcademyApi;
pub use analytics::AnalyticsApi;
pub use claude_code::ClaudeCodeSettingsApi;
pub use claude_tag::{
    ClaudeTagBundleCredentialsApi, ClaudeTagBundleDomainsApi, ClaudeTagBundleTargetsApi,
    ClaudeTagBundlesApi, ClaudeTagSlackChannelsApi, ClaudeTagSlackWorkspacesApi,
};
pub use compliance_settings::ComplianceSettingsApi;
pub use connectors::{ConnectorRequestBlocksApi, ConnectorRequestsApi, ConnectorsApi};
pub use external_keys::ExternalKeysApi;
pub use external_storage::ExternalStorageApi;
pub use google_data_controls::GoogleDataControlsApi;
pub use ip_allowlist::IpAllowlistApi;
pub use plugins::{
    PluginInstallationSettingsApi, PluginMarketplacesApi, PluginVersionsApi, PluginsApi,
};
pub use project_tags::ProjectTagsApi;
pub use rate_limits::{RateLimitsApi, WorkspaceRateLimitsApi};
pub use rbac::{RbacGroupMembersApi, RbacGroupsApi, RbacRolesApi};
pub use spend_limits::{SpendLimitIncreaseRequestsApi, SpendLimitsApi};
pub use telemetry_destinations::TelemetryDestinationsApi;
pub use webhook_endpoints::WebhookEndpointsApi;
