//! Access bundles.

use crate::api::resource::{route, Resource};
use crate::client::{beta_headers, Client};
use crate::error::Result;
use crate::models::organization::{
    ClaudeTagBundle, ClaudeTagBundleCreateRequest, ClaudeTagBundleCredential,
    ClaudeTagBundleCredentialCreateRequest, ClaudeTagBundleCredentialListParams,
    ClaudeTagBundleCredentialUpdateRequest, ClaudeTagBundleDomain,
    ClaudeTagBundleDomainCreateRequest, ClaudeTagBundleDomainListParams,
    ClaudeTagBundleDomainUpdateRequest, ClaudeTagBundleListParams, ClaudeTagBundlePlugins,
    ClaudeTagBundlePluginsUpdateRequest, ClaudeTagBundleRepositories,
    ClaudeTagBundleRepositoriesUpdateRequest, ClaudeTagBundleTarget,
    ClaudeTagBundleTargetListParams, ClaudeTagBundleTargetParams, ClaudeTagBundleUpdateRequest,
    DeletedClaudeTagBundleCredential, DeletedClaudeTagBundleDomain, DeletedClaudeTagBundleTarget,
};
use crate::types::{HttpMethod, PageStream, PaginationLimits, RequestOptions, TokenPage};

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
    ///
    /// Send the secret again when the update changes a setting in `auth` or lets the
    /// credential match more requests.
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
    ///
    /// A new `action` needs `ports`, `methods` and `path_patterns` along with it.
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
