//! Plugins and their marketplaces.

use crate::{
    api::resource::{route, with_query, Resource},
    client::Client,
    error::Result,
    models::organization::{
        DeletedPlugin, DeletedPluginInstallationSetting, Plugin, PluginFile, PluginGetParams,
        PluginInstallationSetting, PluginInstallationSettingListParams,
        PluginInstallationSettingUpdateRequest, PluginListParams, PluginMarketplace,
        PluginMarketplaceGetParams, PluginMarketplaceListParams, PluginMarketplaceUpdateRequest,
        PluginMarketplaceValidateRepositoryRequest, PluginMarketplaceValidation, PluginShare,
        PluginShareListParams, PluginUpdateRequest, PluginVersion, PluginVersionGetParams,
        PluginVersionListParams,
    },
    types::{HttpMethod, PageStream, PaginationLimits, RequestOptions, TokenPage},
};
use reqwest::multipart::{Form, Part};

/// API client for plugin marketplaces (`/v1/organizations/plugin_marketplaces`).
#[derive(Clone)]
pub struct PluginMarketplacesApi {
    resource: Resource,
}

impl PluginMarketplacesApi {
    /// Create a client.
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::admin(client, &[]),
        }
    }

    /// Get a plugin marketplace.
    pub async fn get(
        &self,
        marketplace_id: &str,
        params: Option<PluginMarketplaceGetParams>,
        options: Option<RequestOptions>,
    ) -> Result<PluginMarketplace> {
        let path = route("/organizations/plugin_marketplaces/{}", &[marketplace_id])?;
        let path = with_query(&path, params.as_ref())?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Change the default preference of a plugin marketplace.
    pub async fn update(
        &self,
        marketplace_id: &str,
        request: PluginMarketplaceUpdateRequest,
        options: Option<RequestOptions>,
    ) -> Result<PluginMarketplace> {
        let path = route("/organizations/plugin_marketplaces/{}", &[marketplace_id])?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// List plugin marketplaces, one page at a time.
    pub async fn list(
        &self,
        params: Option<PluginMarketplaceListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<PluginMarketplace>> {
        self.resource
            .list(
                "/organizations/plugin_marketplaces",
                params.as_ref(),
                options,
            )
            .await
    }

    /// Walk every page of plugin marketplaces, within the given limits.
    pub fn pages(
        &self,
        params: PluginMarketplaceListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<PluginMarketplace>> {
        self.resource.pages(
            "/organizations/plugin_marketplaces".to_owned(),
            params,
            limits,
            options,
        )
    }

    /// Check a marketplace archive before uploading it.
    pub async fn validate_archive(
        &self,
        archive: Vec<u8>,
        options: Option<RequestOptions>,
    ) -> Result<PluginMarketplaceValidation> {
        let form = Form::new().part("archive", Part::bytes(archive).file_name("marketplace.zip"));
        let path = "/organizations/plugin_marketplaces/validate_archive";
        self.resource
            .client()
            .request_multipart_admin(HttpMethod::Post, path, form, options)
            .await
    }

    /// Check a repository before adding it as a marketplace.
    pub async fn validate_repository(
        &self,
        request: PluginMarketplaceValidateRepositoryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PluginMarketplaceValidation> {
        self.resource
            .send(
                HttpMethod::Post,
                "/organizations/plugin_marketplaces/validate_repository",
                &request,
                options,
            )
            .await
    }
}

/// API client for installation settings
/// (`/v1/organizations/plugins/{plugin_id}/installation_settings`).
#[derive(Clone)]
pub struct PluginInstallationSettingsApi {
    resource: Resource,
    plugin_id: String,
}

impl PluginInstallationSettingsApi {
    /// Create a client for the plugin with the given ID.
    pub fn new(client: Client, plugin_id: impl Into<String>) -> Self {
        Self {
            resource: Resource::admin(client, &[]),
            plugin_id: plugin_id.into(),
        }
    }

    /// Set a target's preference. `target` is `organization` or the ID of an RBAC group.
    pub async fn update(
        &self,
        target: &str,
        request: PluginInstallationSettingUpdateRequest,
        options: Option<RequestOptions>,
    ) -> Result<PluginInstallationSetting> {
        let path = route(
            "/organizations/plugins/{}/installation_settings/{}",
            &[&self.plugin_id, target],
        )?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// List installation settings, one page at a time.
    pub async fn list(
        &self,
        params: Option<PluginInstallationSettingListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<PluginInstallationSetting>> {
        let path = route(
            "/organizations/plugins/{}/installation_settings",
            &[&self.plugin_id],
        )?;
        self.resource.list(&path, params.as_ref(), options).await
    }

    /// Walk every page of installation settings, within the given limits.
    pub fn pages(
        &self,
        params: PluginInstallationSettingListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<PluginInstallationSetting>> {
        let path = route(
            "/organizations/plugins/{}/installation_settings",
            &[&self.plugin_id],
        )?;
        self.resource.pages(path, params, limits, options)
    }

    /// Remove a target's preference, so that the broader one applies.
    pub async fn remove(
        &self,
        target: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeletedPluginInstallationSetting> {
        let path = route(
            "/organizations/plugins/{}/installation_settings/{}",
            &[&self.plugin_id, target],
        )?;
        self.resource
            .request(HttpMethod::Delete, &path, options)
            .await
    }
}

/// API client for plugins (`/v1/organizations/plugins`).
#[derive(Clone)]
pub struct PluginsApi {
    resource: Resource,
}

impl PluginsApi {
    /// Create a client.
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::admin(client, &[]),
        }
    }

    /// A plugin's versions.
    pub fn versions(&self, plugin_id: impl Into<String>) -> PluginVersionsApi {
        PluginVersionsApi::new(self.resource.client().clone(), plugin_id)
    }

    /// Which members a plugin of the organization is for.
    pub fn installation_settings(
        &self,
        plugin_id: impl Into<String>,
    ) -> PluginInstallationSettingsApi {
        PluginInstallationSettingsApi::new(self.resource.client().clone(), plugin_id)
    }

    /// Upload a new plugin to a marketplace, or to the default one.
    ///
    /// `files` holds the plugin's files, or a single `.zip` or `.plugin` archive.
    pub async fn create(
        &self,
        files: Vec<PluginFile>,
        marketplace_id: Option<&str>,
        release_notes: Option<&str>,
        options: Option<RequestOptions>,
    ) -> Result<Plugin> {
        let mut form = plugin_form(files, release_notes);
        if let Some(id) = marketplace_id {
            form = form.text("marketplace_id", id.to_owned());
        }
        self.resource
            .client()
            .request_multipart_admin(HttpMethod::Post, "/organizations/plugins", form, options)
            .await
    }

    /// Get a plugin.
    pub async fn get(
        &self,
        plugin_id: &str,
        params: Option<PluginGetParams>,
        options: Option<RequestOptions>,
    ) -> Result<Plugin> {
        let path = route("/organizations/plugins/{}", &[plugin_id])?;
        let path = with_query(&path, params.as_ref())?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Choose the version of a plugin that members get.
    ///
    /// Versions uploaded later are stored, but members keep getting this one until
    /// you choose another.
    pub async fn update(
        &self,
        plugin_id: &str,
        request: PluginUpdateRequest,
        options: Option<RequestOptions>,
    ) -> Result<Plugin> {
        let path = route("/organizations/plugins/{}", &[plugin_id])?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// List plugins, one page at a time.
    pub async fn list(
        &self,
        params: Option<PluginListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<Plugin>> {
        self.resource
            .list("/organizations/plugins", params.as_ref(), options)
            .await
    }

    /// Walk every page of plugins, within the given limits.
    pub fn pages(
        &self,
        params: PluginListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<Plugin>> {
        self.resource
            .pages("/organizations/plugins".to_owned(), params, limits, options)
    }

    /// Delete a plugin.
    pub async fn delete(
        &self,
        plugin_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeletedPlugin> {
        let path = route("/organizations/plugins/{}", &[plugin_id])?;
        self.resource
            .request(HttpMethod::Delete, &path, options)
            .await
    }

    /// List who a plugin is shared with, one page at a time.
    pub async fn shares(
        &self,
        plugin_id: &str,
        params: Option<PluginShareListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<PluginShare>> {
        let path = route("/organizations/plugins/{}/shares", &[plugin_id])?;
        self.resource.list(&path, params.as_ref(), options).await
    }

    /// Walk every page of `shares`, within the given limits.
    pub fn share_pages(
        &self,
        plugin_id: &str,
        params: PluginShareListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<PluginShare>> {
        let path = route("/organizations/plugins/{}/shares", &[plugin_id])?;
        self.resource.pages(path, params, limits, options)
    }
}

/// API client for plugin versions (`/v1/organizations/plugins/{plugin_id}/versions`).
#[derive(Clone)]
pub struct PluginVersionsApi {
    resource: Resource,
    plugin_id: String,
}

impl PluginVersionsApi {
    /// Create a client for the plugin with the given ID.
    pub fn new(client: Client, plugin_id: impl Into<String>) -> Self {
        Self {
            resource: Resource::admin(client, &[]),
            plugin_id: plugin_id.into(),
        }
    }

    /// Upload a new version of the plugin.
    ///
    /// `files` holds the plugin's files, or a single `.zip` or `.plugin` archive.
    pub async fn create(
        &self,
        files: Vec<PluginFile>,
        release_notes: Option<&str>,
        options: Option<RequestOptions>,
    ) -> Result<PluginVersion> {
        let path = route("/organizations/plugins/{}/versions", &[&self.plugin_id])?;
        let form = plugin_form(files, release_notes);
        self.resource
            .client()
            .request_multipart_admin(HttpMethod::Post, &path, form, options)
            .await
    }

    /// Get a plugin version.
    pub async fn get(
        &self,
        version: &str,
        params: Option<PluginVersionGetParams>,
        options: Option<RequestOptions>,
    ) -> Result<PluginVersion> {
        let path = route(
            "/organizations/plugins/{}/versions/{}",
            &[&self.plugin_id, version],
        )?;
        let path = with_query(&path, params.as_ref())?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// List plugin versions, one page at a time.
    pub async fn list(
        &self,
        params: Option<PluginVersionListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<PluginVersion>> {
        let path = route("/organizations/plugins/{}/versions", &[&self.plugin_id])?;
        self.resource.list(&path, params.as_ref(), options).await
    }

    /// Walk every page of plugin versions, within the given limits.
    pub fn pages(
        &self,
        params: PluginVersionListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<PluginVersion>> {
        let path = route("/organizations/plugins/{}/versions", &[&self.plugin_id])?;
        self.resource.pages(path, params, limits, options)
    }

    /// Download the files of a version, as a zip archive. The request is sent once.
    pub async fn download(
        &self,
        version: &str,
        options: Option<RequestOptions>,
    ) -> Result<Vec<u8>> {
        let path = route(
            "/organizations/plugins/{}/versions/{}/content",
            &[&self.plugin_id, version],
        )?;
        self.resource.client().download_admin(&path, options).await
    }
}

fn plugin_form(files: Vec<PluginFile>, release_notes: Option<&str>) -> Form {
    let mut form = Form::new();
    for file in files {
        form = form.part("files[]", Part::bytes(file.content).file_name(file.path));
    }
    if let Some(notes) = release_notes {
        form = form.text("release_notes", notes.to_owned());
    }
    form
}
