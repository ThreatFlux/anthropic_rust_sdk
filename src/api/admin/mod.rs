//! Admin API modules

pub mod api_keys;
pub mod organization;
pub mod usage;
pub mod workspace;

use crate::{
    api::organization::{
        AcademyApi, AnalyticsApi, ClaudeCodeSettingsApi, ClaudeTagBundlesApi,
        ClaudeTagSlackChannelsApi, ClaudeTagSlackWorkspacesApi, ComplianceSettingsApi,
        ConnectorRequestBlocksApi, ConnectorRequestsApi, ConnectorsApi, ExternalKeysApi,
        ExternalStorageApi, GoogleDataControlsApi, IpAllowlistApi, PluginMarketplacesApi,
        PluginsApi, ProjectTagsApi, RateLimitsApi, RbacGroupsApi, RbacRolesApi, SpendLimitsApi,
        TelemetryDestinationsApi, WebhookEndpointsApi, WorkspaceRateLimitsApi,
    },
    client::Client,
};

/// Admin API client (requires admin key)
#[derive(Clone)]
pub struct AdminApi {
    client: Client,
}

impl AdminApi {
    /// Create a new Admin API client
    pub fn new(client: Client) -> Self {
        Self { client }
    }

    /// Access organization endpoints
    pub fn organization(&self) -> organization::OrganizationApi {
        organization::OrganizationApi::new(self.client.clone())
    }

    /// Access organization user/invite endpoints.
    pub fn users(&self) -> organization::OrganizationApi {
        self.organization()
    }

    /// Backwards-compatible alias for user/member management.
    pub fn members(&self) -> organization::OrganizationApi {
        self.organization()
    }

    /// Access workspace endpoints  
    pub fn workspaces(&self) -> workspace::WorkspaceApi {
        workspace::WorkspaceApi::new(self.client.clone())
    }

    /// Access API keys endpoints
    pub fn api_keys(&self) -> api_keys::ApiKeysApi {
        api_keys::ApiKeysApi::new(self.client.clone())
    }

    /// Access usage endpoints
    pub fn usage(&self) -> usage::UsageApi {
        usage::UsageApi::new(self.client.clone())
    }

    /// Activity, usage and cost across the products.
    pub fn analytics(&self) -> AnalyticsApi {
        AnalyticsApi::new(self.client.clone())
    }

    /// Courses at Claude Academy.
    pub fn academy(&self) -> AcademyApi {
        AcademyApi::new(self.client.clone())
    }

    /// Managed settings of Claude Code.
    pub fn claude_code_settings(&self) -> ClaudeCodeSettingsApi {
        ClaudeCodeSettingsApi::new(self.client.clone())
    }

    /// What Claude can use in Slack.
    pub fn claude_tag_bundles(&self) -> ClaudeTagBundlesApi {
        ClaudeTagBundlesApi::new(self.client.clone())
    }

    /// Settings of Claude in Slack channels.
    pub fn claude_tag_slack_channels(&self) -> ClaudeTagSlackChannelsApi {
        ClaudeTagSlackChannelsApi::new(self.client.clone())
    }

    /// Settings of Claude in Slack workspaces.
    pub fn claude_tag_slack_workspaces(&self) -> ClaudeTagSlackWorkspacesApi {
        ClaudeTagSlackWorkspacesApi::new(self.client.clone())
    }

    /// Compliance settings.
    pub fn compliance_settings(&self) -> ComplianceSettingsApi {
        ComplianceSettingsApi::new(self.client.clone())
    }

    /// Connectors.
    pub fn connectors(&self) -> ConnectorsApi {
        ConnectorsApi::new(self.client.clone())
    }

    /// Requests of members for connectors.
    pub fn connector_requests(&self) -> ConnectorRequestsApi {
        ConnectorRequestsApi::new(self.client.clone())
    }

    /// Connectors that members can no longer ask for.
    pub fn connector_request_blocks(&self) -> ConnectorRequestBlocksApi {
        ConnectorRequestBlocksApi::new(self.client.clone())
    }

    /// Your own encryption keys.
    pub fn external_keys(&self) -> ExternalKeysApi {
        ExternalKeysApi::new(self.client.clone())
    }

    /// Storage in your own buckets.
    pub fn external_storage(&self) -> ExternalStorageApi {
        ExternalStorageApi::new(self.client.clone())
    }

    /// Encryption keys and storage of Google Cloud projects.
    pub fn google_data_controls(&self) -> GoogleDataControlsApi {
        GoogleDataControlsApi::new(self.client.clone())
    }

    /// The IP allowlist.
    pub fn ip_allowlist(&self) -> IpAllowlistApi {
        IpAllowlistApi::new(self.client.clone())
    }

    /// Plugins.
    pub fn plugins(&self) -> PluginsApi {
        PluginsApi::new(self.client.clone())
    }

    /// Plugin marketplaces.
    pub fn plugin_marketplaces(&self) -> PluginMarketplacesApi {
        PluginMarketplacesApi::new(self.client.clone())
    }

    /// Tags of claude.ai projects.
    pub fn project_tags(&self) -> ProjectTagsApi {
        ProjectTagsApi::new(self.client.clone())
    }

    /// The organization's rate limits.
    pub fn rate_limits(&self) -> RateLimitsApi {
        RateLimitsApi::new(self.client.clone())
    }

    /// A workspace's rate limits.
    pub fn workspace_rate_limits(&self, workspace_id: impl Into<String>) -> WorkspaceRateLimitsApi {
        WorkspaceRateLimitsApi::new(self.client.clone(), workspace_id)
    }

    /// RBAC groups.
    pub fn rbac_groups(&self) -> RbacGroupsApi {
        RbacGroupsApi::new(self.client.clone())
    }

    /// RBAC roles.
    pub fn rbac_roles(&self) -> RbacRolesApi {
        RbacRolesApi::new(self.client.clone())
    }

    /// Spend limits.
    pub fn spend_limits(&self) -> SpendLimitsApi {
        SpendLimitsApi::new(self.client.clone())
    }

    /// Where telemetry is sent.
    pub fn telemetry_destinations(&self) -> TelemetryDestinationsApi {
        TelemetryDestinationsApi::new(self.client.clone())
    }

    /// Webhook endpoints.
    pub fn webhook_endpoints(&self) -> WebhookEndpointsApi {
        WebhookEndpointsApi::new(self.client.clone())
    }
}
