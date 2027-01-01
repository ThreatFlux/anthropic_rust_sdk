//! Vaults and the credentials in them.

use crate::{
    api::resource::{route, Resource},
    client::{beta_headers, Client},
    error::Result,
    models::managed_agents::{
        Credential, CredentialCreateRequest, CredentialListParams, CredentialUpdateRequest,
        CredentialValidation, DeletedCredential, DeletedVault, Vault, VaultCreateRequest,
        VaultListParams, VaultUpdateRequest,
    },
    types::{HttpMethod, PageStream, PaginationLimits, RequestOptions, TokenPage},
};

/// API client for credentials (`/v1/vaults/{vault_id}/credentials`).
#[derive(Clone)]
pub struct CredentialsApi {
    resource: Resource,
    vault_id: String,
}

impl CredentialsApi {
    /// Create a client for the vault with the given ID.
    pub fn new(client: Client, vault_id: impl Into<String>) -> Self {
        Self {
            resource: Resource::workspace(client, &[beta_headers::MANAGED_AGENTS]),
            vault_id: vault_id.into(),
        }
    }

    /// Create a credential.
    pub async fn create(
        &self,
        request: CredentialCreateRequest,
        options: Option<RequestOptions>,
    ) -> Result<Credential> {
        let path = route("/vaults/{}/credentials", &[&self.vault_id])?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// Get a credential.
    pub async fn get(
        &self,
        credential_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<Credential> {
        let path = route(
            "/vaults/{}/credentials/{}",
            &[&self.vault_id, credential_id],
        )?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Update a credential. Fields left out of the request keep their value.
    pub async fn update(
        &self,
        credential_id: &str,
        request: CredentialUpdateRequest,
        options: Option<RequestOptions>,
    ) -> Result<Credential> {
        let path = route(
            "/vaults/{}/credentials/{}",
            &[&self.vault_id, credential_id],
        )?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// List credentials, one page at a time.
    pub async fn list(
        &self,
        params: Option<CredentialListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<Credential>> {
        let path = route("/vaults/{}/credentials", &[&self.vault_id])?;
        self.resource.list(&path, params.as_ref(), options).await
    }

    /// Walk every page of credentials, within the given limits.
    pub fn pages(
        &self,
        params: CredentialListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<Credential>> {
        let path = route("/vaults/{}/credentials", &[&self.vault_id])?;
        self.resource.pages(path, params, limits, options)
    }

    /// Delete a credential.
    pub async fn delete(
        &self,
        credential_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeletedCredential> {
        let path = route(
            "/vaults/{}/credentials/{}",
            &[&self.vault_id, credential_id],
        )?;
        self.resource
            .request(HttpMethod::Delete, &path, options)
            .await
    }

    /// Archive a credential.
    pub async fn archive(
        &self,
        credential_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<Credential> {
        let path = route(
            "/vaults/{}/credentials/{}/archive",
            &[&self.vault_id, credential_id],
        )?;
        self.resource
            .request(HttpMethod::Post, &path, options)
            .await
    }

    /// Check a credential against its MCP server.
    pub async fn mcp_oauth_validate(
        &self,
        credential_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<CredentialValidation> {
        let path = route(
            "/vaults/{}/credentials/{}/mcp_oauth_validate",
            &[&self.vault_id, credential_id],
        )?;
        self.resource
            .request(HttpMethod::Post, &path, options)
            .await
    }
}

/// API client for vaults (`/v1/vaults`).
#[derive(Clone)]
pub struct VaultsApi {
    resource: Resource,
}

impl VaultsApi {
    /// Create a client.
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::workspace(client, &[beta_headers::MANAGED_AGENTS]),
        }
    }

    /// A vault's credentials.
    pub fn credentials(&self, vault_id: impl Into<String>) -> CredentialsApi {
        CredentialsApi::new(self.resource.client().clone(), vault_id)
    }

    /// Create a vault.
    pub async fn create(
        &self,
        request: VaultCreateRequest,
        options: Option<RequestOptions>,
    ) -> Result<Vault> {
        self.resource
            .send(HttpMethod::Post, "/vaults", &request, options)
            .await
    }

    /// Get a vault.
    pub async fn get(&self, vault_id: &str, options: Option<RequestOptions>) -> Result<Vault> {
        let path = route("/vaults/{}", &[vault_id])?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Update a vault. Fields left out of the request keep their value.
    pub async fn update(
        &self,
        vault_id: &str,
        request: VaultUpdateRequest,
        options: Option<RequestOptions>,
    ) -> Result<Vault> {
        let path = route("/vaults/{}", &[vault_id])?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// List vaults, one page at a time.
    pub async fn list(
        &self,
        params: Option<VaultListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<Vault>> {
        self.resource
            .list("/vaults", params.as_ref(), options)
            .await
    }

    /// Walk every page of vaults, within the given limits.
    pub fn pages(
        &self,
        params: VaultListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<Vault>> {
        self.resource
            .pages("/vaults".to_owned(), params, limits, options)
    }

    /// Delete a vault.
    pub async fn delete(
        &self,
        vault_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeletedVault> {
        let path = route("/vaults/{}", &[vault_id])?;
        self.resource
            .request(HttpMethod::Delete, &path, options)
            .await
    }

    /// Archive a vault.
    pub async fn archive(&self, vault_id: &str, options: Option<RequestOptions>) -> Result<Vault> {
        let path = route("/vaults/{}/archive", &[vault_id])?;
        self.resource
            .request(HttpMethod::Post, &path, options)
            .await
    }
}
