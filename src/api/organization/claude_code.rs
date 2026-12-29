//! Managed settings of Claude Code.

use crate::{
    api::resource::{route, Resource},
    client::{beta_headers, Client},
    error::Result,
    models::organization::{
        ClaudeCodeDefaultSettings, ClaudeCodeDefaultSettingsUpdateRequest, ClaudeCodeGroupSettings,
        ClaudeCodeGroupSettingsListParams, ClaudeCodeGroupSettingsSetRequest,
        ClaudeCodeGroupSettingsSummary, ClaudeCodeSettingsConfiguration,
        ClaudeCodeSettingsConfigurationUpdateRequest, DeletedClaudeCodeGroupSettings,
    },
    types::{HttpMethod, PageStream, PaginationLimits, RequestOptions, TokenPage},
};

/// API client for managed settings of Claude Code
/// (`/v1/organizations/claude_code/managed_settings`).
#[derive(Clone)]
pub struct ClaudeCodeSettingsApi {
    resource: Resource,
}

impl ClaudeCodeSettingsApi {
    /// Create a client.
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::admin(client, &[beta_headers::CLAUDE_CODE_MANAGED_SETTINGS]),
        }
    }

    /// Get how settings are assigned.
    pub async fn get_configuration(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<ClaudeCodeSettingsConfiguration> {
        self.resource
            .request(
                HttpMethod::Get,
                "/organizations/claude_code/managed_settings/configuration",
                options,
            )
            .await
    }

    /// Change how settings are assigned.
    pub async fn update_configuration(
        &self,
        request: ClaudeCodeSettingsConfigurationUpdateRequest,
        options: Option<RequestOptions>,
    ) -> Result<ClaudeCodeSettingsConfiguration> {
        self.resource
            .send(
                HttpMethod::Post,
                "/organizations/claude_code/managed_settings/configuration",
                &request,
                options,
            )
            .await
    }

    /// Get the settings for members without a group of their own.
    pub async fn get_default(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<ClaudeCodeDefaultSettings> {
        self.resource
            .request(
                HttpMethod::Get,
                "/organizations/claude_code/managed_settings/rbac_group_default",
                options,
            )
            .await
    }

    /// Replace the settings for members without a group of their own.
    pub async fn update_default(
        &self,
        request: ClaudeCodeDefaultSettingsUpdateRequest,
        options: Option<RequestOptions>,
    ) -> Result<ClaudeCodeDefaultSettings> {
        self.resource
            .send(
                HttpMethod::Post,
                "/organizations/claude_code/managed_settings/rbac_group_default",
                &request,
                options,
            )
            .await
    }

    /// Get a group's settings.
    pub async fn get_group(
        &self,
        rbac_group_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ClaudeCodeGroupSettings> {
        let path = route(
            "/organizations/claude_code/managed_settings/rbac_groups/{}",
            &[rbac_group_id],
        )?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// List the groups with settings, one page at a time.
    pub async fn list_groups(
        &self,
        params: Option<ClaudeCodeGroupSettingsListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<ClaudeCodeGroupSettingsSummary>> {
        self.resource
            .list(
                "/organizations/claude_code/managed_settings/rbac_groups",
                params.as_ref(),
                options,
            )
            .await
    }

    /// Walk every page of `list_groups`, within the given limits.
    pub fn group_pages(
        &self,
        params: ClaudeCodeGroupSettingsListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<ClaudeCodeGroupSettingsSummary>> {
        self.resource.pages(
            "/organizations/claude_code/managed_settings/rbac_groups".to_owned(),
            params,
            limits,
            options,
        )
    }

    /// Delete a group's settings.
    pub async fn delete_group(
        &self,
        rbac_group_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeletedClaudeCodeGroupSettings> {
        let path = route(
            "/organizations/claude_code/managed_settings/rbac_groups/{}",
            &[rbac_group_id],
        )?;
        self.resource
            .request(HttpMethod::Delete, &path, options)
            .await
    }

    /// Replace a group's settings.
    pub async fn set_group(
        &self,
        rbac_group_id: &str,
        request: ClaudeCodeGroupSettingsSetRequest,
        options: Option<RequestOptions>,
    ) -> Result<ClaudeCodeGroupSettings> {
        let path = route(
            "/organizations/claude_code/managed_settings/rbac_groups/{}",
            &[rbac_group_id],
        )?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }
}
