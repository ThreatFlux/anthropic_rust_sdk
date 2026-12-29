//! Your own encryption keys.

use crate::{
    api::resource::{route, Resource},
    client::Client,
    error::Result,
    models::organization::{
        DeletedExternalKey, ExternalKey, ExternalKeyCreateRequest, ExternalKeyListParams,
        ExternalKeyUpdateRequest, ExternalKeyValidation,
    },
    types::{HttpMethod, PageStream, PaginationLimits, RequestOptions, TokenPage},
};

/// API client for external keys (`/v1/organizations/external_keys`).
#[derive(Clone)]
pub struct ExternalKeysApi {
    resource: Resource,
}

impl ExternalKeysApi {
    /// Create a client.
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::admin(client, &[]),
        }
    }

    /// Create an external key.
    pub async fn create(
        &self,
        request: ExternalKeyCreateRequest,
        options: Option<RequestOptions>,
    ) -> Result<ExternalKey> {
        self.resource
            .send(
                HttpMethod::Post,
                "/organizations/external_keys",
                &request,
                options,
            )
            .await
    }

    /// Get an external key.
    pub async fn get(
        &self,
        external_key_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ExternalKey> {
        let path = route("/organizations/external_keys/{}", &[external_key_id])?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Update an external key. Fields left out of the request keep their value.
    pub async fn update(
        &self,
        external_key_id: &str,
        request: ExternalKeyUpdateRequest,
        options: Option<RequestOptions>,
    ) -> Result<ExternalKey> {
        let path = route("/organizations/external_keys/{}", &[external_key_id])?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// List external keys, one page at a time.
    pub async fn list(
        &self,
        params: Option<ExternalKeyListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<ExternalKey>> {
        self.resource
            .list("/organizations/external_keys", params.as_ref(), options)
            .await
    }

    /// Walk every page of external keys, within the given limits.
    pub fn pages(
        &self,
        params: ExternalKeyListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<ExternalKey>> {
        self.resource.pages(
            "/organizations/external_keys".to_owned(),
            params,
            limits,
            options,
        )
    }

    /// Delete an external key.
    pub async fn delete(
        &self,
        external_key_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeletedExternalKey> {
        let path = route("/organizations/external_keys/{}", &[external_key_id])?;
        self.resource
            .request(HttpMethod::Delete, &path, options)
            .await
    }

    /// Check that Anthropic can use a key.
    pub async fn validate(
        &self,
        external_key_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ExternalKeyValidation> {
        let path = route(
            "/organizations/external_keys/{}/validate",
            &[external_key_id],
        )?;
        self.resource
            .request(HttpMethod::Post, &path, options)
            .await
    }
}
