//! Webhook endpoints.

use crate::{
    api::resource::{route, Resource},
    client::{beta_headers, Client},
    error::Result,
    models::organization::{
        DeletedWebhookEndpoint, NewWebhookEndpoint, WebhookEndpoint, WebhookEndpointCreateRequest,
        WebhookEndpointListParams, WebhookEndpointUpdateRequest, WebhookSigningSecret,
    },
    types::{HttpMethod, PaginatedResponse, RequestOptions},
};

/// API client for webhook endpoints (`/v1/organizations/webhooks`).
#[derive(Clone)]
pub struct WebhookEndpointsApi {
    resource: Resource,
}

impl WebhookEndpointsApi {
    /// Create a client.
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::admin(client, &[beta_headers::WEBHOOKS]),
        }
    }

    /// Create a webhook endpoint.
    pub async fn create(
        &self,
        request: WebhookEndpointCreateRequest,
        options: Option<RequestOptions>,
    ) -> Result<NewWebhookEndpoint> {
        self.resource
            .send(
                HttpMethod::Post,
                "/organizations/webhooks",
                &request,
                options,
            )
            .await
    }

    /// Get a webhook endpoint.
    pub async fn get(
        &self,
        webhook_endpoint_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<WebhookEndpoint> {
        let path = route("/organizations/webhooks/{}", &[webhook_endpoint_id])?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Update a webhook endpoint. Fields left out of the request keep their value.
    pub async fn update(
        &self,
        webhook_endpoint_id: &str,
        request: WebhookEndpointUpdateRequest,
        options: Option<RequestOptions>,
    ) -> Result<WebhookEndpoint> {
        let path = route("/organizations/webhooks/{}", &[webhook_endpoint_id])?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// List webhook endpoints, one page at a time.
    pub async fn list(
        &self,
        params: Option<WebhookEndpointListParams>,
        options: Option<RequestOptions>,
    ) -> Result<PaginatedResponse<WebhookEndpoint>> {
        self.resource
            .list("/organizations/webhooks", params.as_ref(), options)
            .await
    }

    /// Delete a webhook endpoint.
    pub async fn delete(
        &self,
        webhook_endpoint_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeletedWebhookEndpoint> {
        let path = route("/organizations/webhooks/{}", &[webhook_endpoint_id])?;
        self.resource
            .request(HttpMethod::Delete, &path, options)
            .await
    }

    /// Replace the signing secret. The old one stops working.
    pub async fn regenerate_signing_secret(
        &self,
        webhook_endpoint_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<WebhookSigningSecret> {
        let path = route(
            "/organizations/webhooks/{}/regenerate_signing_secret",
            &[webhook_endpoint_id],
        )?;
        self.resource
            .request(HttpMethod::Post, &path, options)
            .await
    }
}
