//! Claude in Slack.

use crate::{
    api::resource::{route, with_query, Resource},
    client::{beta_headers, Client},
    error::Result,
    models::organization::{
        ClaudeTagBundle, ClaudeTagBundleCreateRequest, ClaudeTagBundleCredential,
        ClaudeTagBundleCredentialCreateRequest, ClaudeTagBundleCredentialListParams,
        ClaudeTagBundleCredentialUpdateRequest, ClaudeTagBundleDomain,
        ClaudeTagBundleDomainCreateRequest, ClaudeTagBundleDomainListParams,
        ClaudeTagBundleDomainUpdateRequest, ClaudeTagBundleListParams, ClaudeTagBundlePlugins,
        ClaudeTagBundlePluginsUpdateRequest, ClaudeTagBundleRepositories,
        ClaudeTagBundleRepositoriesUpdateRequest, ClaudeTagBundleTarget,
        ClaudeTagBundleTargetListParams, ClaudeTagBundleTargetParams, ClaudeTagBundleUpdateRequest,
        ClaudeTagSlackChannel, ClaudeTagSlackChannelCreateRequest, ClaudeTagSlackChannelGetParams,
        ClaudeTagSlackChannelListParams, ClaudeTagSlackChannelUpdateRequest,
        ClaudeTagSlackWorkspace, ClaudeTagSlackWorkspaceGetParams,
        ClaudeTagSlackWorkspaceListParams, ClaudeTagSlackWorkspaceUpdateRequest,
        DeletedClaudeTagBundleCredential, DeletedClaudeTagBundleDomain,
        DeletedClaudeTagBundleTarget, DeletedClaudeTagSlackChannel,
    },
    types::{HttpMethod, PageStream, PaginationLimits, RequestOptions, TokenPage},
};

/// API client for Slack channels (`/v1/organizations/claude_tag/slack_channels`).
#[derive(Clone)]
pub struct ClaudeTagSlackChannelsApi {
    resource: Resource,
}

impl ClaudeTagSlackChannelsApi {
    /// Create a client.
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::admin(client, &[beta_headers::CLAUDE_TAG]),
        }
    }

    /// Create a Slack channel.
    pub async fn create(
        &self,
        request: ClaudeTagSlackChannelCreateRequest,
        options: Option<RequestOptions>,
    ) -> Result<ClaudeTagSlackChannel> {
        self.resource
            .send(
                HttpMethod::Post,
                "/organizations/claude_tag/slack_channels",
                &request,
                options,
            )
            .await
    }

    /// Get a Slack channel.
    pub async fn get(
        &self,
        id: &str,
        params: Option<ClaudeTagSlackChannelGetParams>,
        options: Option<RequestOptions>,
    ) -> Result<ClaudeTagSlackChannel> {
        let path = route("/organizations/claude_tag/slack_channels/{}", &[id])?;
        let path = with_query(&path, params.as_ref())?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Update a Slack channel. Fields left out of the request keep their value.
    pub async fn update(
        &self,
        id: &str,
        request: ClaudeTagSlackChannelUpdateRequest,
        options: Option<RequestOptions>,
    ) -> Result<ClaudeTagSlackChannel> {
        let path = route("/organizations/claude_tag/slack_channels/{}", &[id])?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// List Slack channels, one page at a time.
    pub async fn list(
        &self,
        params: ClaudeTagSlackChannelListParams,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<ClaudeTagSlackChannel>> {
        self.resource
            .list(
                "/organizations/claude_tag/slack_channels",
                Some(&params),
                options,
            )
            .await
    }

    /// Walk every page of Slack channels, within the given limits.
    pub fn pages(
        &self,
        params: ClaudeTagSlackChannelListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<ClaudeTagSlackChannel>> {
        self.resource.pages(
            "/organizations/claude_tag/slack_channels".to_owned(),
            params,
            limits,
            options,
        )
    }

    /// Delete a Slack channel.
    pub async fn delete(
        &self,
        id: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeletedClaudeTagSlackChannel> {
        let path = route("/organizations/claude_tag/slack_channels/{}", &[id])?;
        self.resource
            .request(HttpMethod::Delete, &path, options)
            .await
    }
}

/// API client for Slack workspaces (`/v1/organizations/claude_tag/slack_workspaces`).
#[derive(Clone)]
pub struct ClaudeTagSlackWorkspacesApi {
    resource: Resource,
}

impl ClaudeTagSlackWorkspacesApi {
    /// Create a client.
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::admin(client, &[beta_headers::CLAUDE_TAG]),
        }
    }

    /// Get a Slack workspace.
    pub async fn get(
        &self,
        id: &str,
        params: Option<ClaudeTagSlackWorkspaceGetParams>,
        options: Option<RequestOptions>,
    ) -> Result<ClaudeTagSlackWorkspace> {
        let path = route("/organizations/claude_tag/slack_workspaces/{}", &[id])?;
        let path = with_query(&path, params.as_ref())?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Update a Slack workspace. Fields left out of the request keep their value.
    pub async fn update(
        &self,
        id: &str,
        request: ClaudeTagSlackWorkspaceUpdateRequest,
        options: Option<RequestOptions>,
    ) -> Result<ClaudeTagSlackWorkspace> {
        let path = route("/organizations/claude_tag/slack_workspaces/{}", &[id])?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// List Slack workspaces, one page at a time.
    pub async fn list(
        &self,
        params: Option<ClaudeTagSlackWorkspaceListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<ClaudeTagSlackWorkspace>> {
        self.resource
            .list(
                "/organizations/claude_tag/slack_workspaces",
                params.as_ref(),
                options,
            )
            .await
    }

    /// Walk every page of Slack workspaces, within the given limits.
    pub fn pages(
        &self,
        params: ClaudeTagSlackWorkspaceListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<ClaudeTagSlackWorkspace>> {
        self.resource.pages(
            "/organizations/claude_tag/slack_workspaces".to_owned(),
            params,
            limits,
            options,
        )
    }
}

/// API client for bundles (`/v1/organizations/claude_tag/bundles`).
#[derive(Clone)]
pub struct ClaudeTagBundlesApi {
    resource: Resource,
}

impl ClaudeTagBundlesApi {
    /// Create a client.
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::admin(client, &[beta_headers::CLAUDE_TAG]),
        }
    }

    /// A bundle's credentials.
    pub fn credentials(&self, bundle_id: impl Into<String>) -> ClaudeTagBundleCredentialsApi {
        ClaudeTagBundleCredentialsApi::new(self.resource.client().clone(), bundle_id)
    }

    /// A bundle's domain rules.
    pub fn domains(&self, bundle_id: impl Into<String>) -> ClaudeTagBundleDomainsApi {
        ClaudeTagBundleDomainsApi::new(self.resource.client().clone(), bundle_id)
    }

    /// Where a bundle applies.
    pub fn targets(&self, bundle_id: impl Into<String>) -> ClaudeTagBundleTargetsApi {
        ClaudeTagBundleTargetsApi::new(self.resource.client().clone(), bundle_id)
    }

    /// Create a bundle.
    pub async fn create(
        &self,
        request: ClaudeTagBundleCreateRequest,
        options: Option<RequestOptions>,
    ) -> Result<ClaudeTagBundle> {
        self.resource
            .send(
                HttpMethod::Post,
                "/organizations/claude_tag/bundles",
                &request,
                options,
            )
            .await
    }

    /// Get a bundle.
    pub async fn get(
        &self,
        bundle_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ClaudeTagBundle> {
        let path = route("/organizations/claude_tag/bundles/{}", &[bundle_id])?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Update a bundle. Fields left out of the request keep their value.
    pub async fn update(
        &self,
        bundle_id: &str,
        request: ClaudeTagBundleUpdateRequest,
        options: Option<RequestOptions>,
    ) -> Result<ClaudeTagBundle> {
        let path = route("/organizations/claude_tag/bundles/{}", &[bundle_id])?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// List bundles, one page at a time.
    pub async fn list(
        &self,
        params: Option<ClaudeTagBundleListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<ClaudeTagBundle>> {
        self.resource
            .list(
                "/organizations/claude_tag/bundles",
                params.as_ref(),
                options,
            )
            .await
    }

    /// Walk every page of bundles, within the given limits.
    pub fn pages(
        &self,
        params: ClaudeTagBundleListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<ClaudeTagBundle>> {
        self.resource.pages(
            "/organizations/claude_tag/bundles".to_owned(),
            params,
            limits,
            options,
        )
    }

    /// Get a bundle's plugins.
    pub async fn get_plugins(
        &self,
        bundle_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ClaudeTagBundlePlugins> {
        let path = route("/organizations/claude_tag/bundles/{}/plugins", &[bundle_id])?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Change a bundle's plugins.
    pub async fn update_plugins(
        &self,
        bundle_id: &str,
        request: ClaudeTagBundlePluginsUpdateRequest,
        options: Option<RequestOptions>,
    ) -> Result<ClaudeTagBundlePlugins> {
        let path = route("/organizations/claude_tag/bundles/{}/plugins", &[bundle_id])?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// Get the repositories that a bundle gives access to.
    pub async fn get_repositories(
        &self,
        bundle_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ClaudeTagBundleRepositories> {
        let path = route(
            "/organizations/claude_tag/bundles/{}/repositories",
            &[bundle_id],
        )?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Change the repositories that a bundle gives access to.
    pub async fn update_repositories(
        &self,
        bundle_id: &str,
        request: ClaudeTagBundleRepositoriesUpdateRequest,
        options: Option<RequestOptions>,
    ) -> Result<ClaudeTagBundleRepositories> {
        let path = route(
            "/organizations/claude_tag/bundles/{}/repositories",
            &[bundle_id],
        )?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }
}

/// API client for credentials (`/v1/organizations/claude_tag/bundles/{bundle_id}/credentials`).
#[derive(Clone)]
pub struct ClaudeTagBundleCredentialsApi {
    resource: Resource,
    bundle_id: String,
}

impl ClaudeTagBundleCredentialsApi {
    /// Create a client for the bundle with the given ID.
    pub fn new(client: Client, bundle_id: impl Into<String>) -> Self {
        Self {
            resource: Resource::admin(client, &[beta_headers::CLAUDE_TAG]),
            bundle_id: bundle_id.into(),
        }
    }

    /// Create a credential.
    pub async fn create(
        &self,
        request: ClaudeTagBundleCredentialCreateRequest,
        options: Option<RequestOptions>,
    ) -> Result<ClaudeTagBundleCredential> {
        let path = route(
            "/organizations/claude_tag/bundles/{}/credentials",
            &[&self.bundle_id],
        )?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// Get a credential.
    pub async fn get(
        &self,
        credential_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ClaudeTagBundleCredential> {
        let path = route(
            "/organizations/claude_tag/bundles/{}/credentials/{}",
            &[&self.bundle_id, credential_id],
        )?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Update a credential. Fields left out of the request keep their value.
    pub async fn update(
        &self,
        credential_id: &str,
        request: ClaudeTagBundleCredentialUpdateRequest,
        options: Option<RequestOptions>,
    ) -> Result<ClaudeTagBundleCredential> {
        let path = route(
            "/organizations/claude_tag/bundles/{}/credentials/{}",
            &[&self.bundle_id, credential_id],
        )?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// List credentials, one page at a time.
    pub async fn list(
        &self,
        params: Option<ClaudeTagBundleCredentialListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<ClaudeTagBundleCredential>> {
        let path = route(
            "/organizations/claude_tag/bundles/{}/credentials",
            &[&self.bundle_id],
        )?;
        self.resource.list(&path, params.as_ref(), options).await
    }

    /// Walk every page of credentials, within the given limits.
    pub fn pages(
        &self,
        params: ClaudeTagBundleCredentialListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<ClaudeTagBundleCredential>> {
        let path = route(
            "/organizations/claude_tag/bundles/{}/credentials",
            &[&self.bundle_id],
        )?;
        self.resource.pages(path, params, limits, options)
    }

    /// Delete a credential.
    pub async fn delete(
        &self,
        credential_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeletedClaudeTagBundleCredential> {
        let path = route(
            "/organizations/claude_tag/bundles/{}/credentials/{}",
            &[&self.bundle_id, credential_id],
        )?;
        self.resource
            .request(HttpMethod::Delete, &path, options)
            .await
    }
}

/// API client for domain rules (`/v1/organizations/claude_tag/bundles/{bundle_id}/domains`).
#[derive(Clone)]
pub struct ClaudeTagBundleDomainsApi {
    resource: Resource,
    bundle_id: String,
}

impl ClaudeTagBundleDomainsApi {
    /// Create a client for the bundle with the given ID.
    pub fn new(client: Client, bundle_id: impl Into<String>) -> Self {
        Self {
            resource: Resource::admin(client, &[beta_headers::CLAUDE_TAG]),
            bundle_id: bundle_id.into(),
        }
    }

    /// Create a domain rule.
    pub async fn create(
        &self,
        request: ClaudeTagBundleDomainCreateRequest,
        options: Option<RequestOptions>,
    ) -> Result<ClaudeTagBundleDomain> {
        let path = route(
            "/organizations/claude_tag/bundles/{}/domains",
            &[&self.bundle_id],
        )?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// Get a domain rule.
    pub async fn get(
        &self,
        domain_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ClaudeTagBundleDomain> {
        let path = route(
            "/organizations/claude_tag/bundles/{}/domains/{}",
            &[&self.bundle_id, domain_id],
        )?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Update a domain rule. Fields left out of the request keep their value.
    pub async fn update(
        &self,
        domain_id: &str,
        request: ClaudeTagBundleDomainUpdateRequest,
        options: Option<RequestOptions>,
    ) -> Result<ClaudeTagBundleDomain> {
        let path = route(
            "/organizations/claude_tag/bundles/{}/domains/{}",
            &[&self.bundle_id, domain_id],
        )?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// List domain rules, one page at a time.
    pub async fn list(
        &self,
        params: Option<ClaudeTagBundleDomainListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<ClaudeTagBundleDomain>> {
        let path = route(
            "/organizations/claude_tag/bundles/{}/domains",
            &[&self.bundle_id],
        )?;
        self.resource.list(&path, params.as_ref(), options).await
    }

    /// Walk every page of domain rules, within the given limits.
    pub fn pages(
        &self,
        params: ClaudeTagBundleDomainListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<ClaudeTagBundleDomain>> {
        let path = route(
            "/organizations/claude_tag/bundles/{}/domains",
            &[&self.bundle_id],
        )?;
        self.resource.pages(path, params, limits, options)
    }

    /// Delete a domain rule.
    pub async fn delete(
        &self,
        domain_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeletedClaudeTagBundleDomain> {
        let path = route(
            "/organizations/claude_tag/bundles/{}/domains/{}",
            &[&self.bundle_id, domain_id],
        )?;
        self.resource
            .request(HttpMethod::Delete, &path, options)
            .await
    }
}

/// API client for targets (`/v1/organizations/claude_tag/bundles/{bundle_id}/targets`).
#[derive(Clone)]
pub struct ClaudeTagBundleTargetsApi {
    resource: Resource,
    bundle_id: String,
}

impl ClaudeTagBundleTargetsApi {
    /// Create a client for the bundle with the given ID.
    pub fn new(client: Client, bundle_id: impl Into<String>) -> Self {
        Self {
            resource: Resource::admin(client, &[beta_headers::CLAUDE_TAG]),
            bundle_id: bundle_id.into(),
        }
    }

    /// Create a target.
    pub async fn create(
        &self,
        request: ClaudeTagBundleTargetParams,
        options: Option<RequestOptions>,
    ) -> Result<ClaudeTagBundleTarget> {
        let path = route(
            "/organizations/claude_tag/bundles/{}/targets",
            &[&self.bundle_id],
        )?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// Get a target.
    pub async fn get(
        &self,
        target_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ClaudeTagBundleTarget> {
        let path = route(
            "/organizations/claude_tag/bundles/{}/targets/{}",
            &[&self.bundle_id, target_id],
        )?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// List targets, one page at a time.
    pub async fn list(
        &self,
        params: Option<ClaudeTagBundleTargetListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<ClaudeTagBundleTarget>> {
        let path = route(
            "/organizations/claude_tag/bundles/{}/targets",
            &[&self.bundle_id],
        )?;
        self.resource.list(&path, params.as_ref(), options).await
    }

    /// Walk every page of targets, within the given limits.
    pub fn pages(
        &self,
        params: ClaudeTagBundleTargetListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<ClaudeTagBundleTarget>> {
        let path = route(
            "/organizations/claude_tag/bundles/{}/targets",
            &[&self.bundle_id],
        )?;
        self.resource.pages(path, params, limits, options)
    }

    /// Delete a target.
    pub async fn delete(
        &self,
        target_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeletedClaudeTagBundleTarget> {
        let path = route(
            "/organizations/claude_tag/bundles/{}/targets/{}",
            &[&self.bundle_id, target_id],
        )?;
        self.resource
            .request(HttpMethod::Delete, &path, options)
            .await
    }
}
