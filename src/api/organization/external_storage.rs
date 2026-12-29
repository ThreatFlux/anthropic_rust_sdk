//! Storage in your own buckets.

use crate::{
    api::resource::{route, Resource},
    client::{beta_headers, Client},
    error::Result,
    models::organization::{
        DeletedExternalStorage, ExternalStorage, ExternalStorageCreateRequest,
        ExternalStorageListParams, ExternalStorageUpdateRequest,
    },
    types::{HttpMethod, PageStream, PaginationLimits, RequestOptions, TokenPage},
};

/// API client for external storage buckets (`/v1/organizations/external_storage`).
#[derive(Clone)]
pub struct ExternalStorageApi {
    resource: Resource,
}

impl ExternalStorageApi {
    /// Create a client.
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::admin(client, &[beta_headers::ENTERPRISE_FRONTIER_SAFEGUARDS]),
        }
    }

    /// Create an external storage bucket.
    pub async fn create(
        &self,
        request: ExternalStorageCreateRequest,
        options: Option<RequestOptions>,
    ) -> Result<ExternalStorage> {
        self.resource
            .send(
                HttpMethod::Post,
                "/organizations/external_storage",
                &request,
                options,
            )
            .await
    }

    /// Get an external storage bucket.
    pub async fn get(
        &self,
        external_storage_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ExternalStorage> {
        let path = route("/organizations/external_storage/{}", &[external_storage_id])?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Update an external storage bucket. Fields left out of the request keep their value.
    pub async fn update(
        &self,
        external_storage_id: &str,
        request: ExternalStorageUpdateRequest,
        options: Option<RequestOptions>,
    ) -> Result<ExternalStorage> {
        let path = route("/organizations/external_storage/{}", &[external_storage_id])?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// List external storage buckets, one page at a time.
    pub async fn list(
        &self,
        params: Option<ExternalStorageListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<ExternalStorage>> {
        self.resource
            .list("/organizations/external_storage", params.as_ref(), options)
            .await
    }

    /// Walk every page of external storage buckets, within the given limits.
    pub fn pages(
        &self,
        params: ExternalStorageListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<ExternalStorage>> {
        self.resource.pages(
            "/organizations/external_storage".to_owned(),
            params,
            limits,
            options,
        )
    }

    /// Delete an external storage bucket.
    pub async fn delete(
        &self,
        external_storage_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeletedExternalStorage> {
        let path = route("/organizations/external_storage/{}", &[external_storage_id])?;
        self.resource
            .request(HttpMethod::Delete, &path, options)
            .await
    }

    /// Check a bucket and make it ready for use.
    pub async fn activate(
        &self,
        external_storage_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ExternalStorage> {
        let path = route(
            "/organizations/external_storage/{}/activate",
            &[external_storage_id],
        )?;
        self.resource
            .request(HttpMethod::Post, &path, options)
            .await
    }
}
