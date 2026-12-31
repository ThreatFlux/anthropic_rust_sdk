//! Connectors, and requests for them.

use crate::{
    api::resource::{route, with_query, Resource},
    client::{beta_headers, Client},
    error::Result,
    models::organization::{
        Connector, ConnectorGetParams, ConnectorListParams, ConnectorRbacRole,
        ConnectorRbacRoleListParams, ConnectorRequest, ConnectorRequestBlock,
        ConnectorRequestBlockGetParams, ConnectorRequestBlockListParams,
        ConnectorRequestDenyRequest, ConnectorRequestGetParams, ConnectorRequestListParams,
        ConnectorRequestRequester, ConnectorRequesterListParams, DeletedConnectorRequestBlock,
    },
    types::{HttpMethod, PageStream, PaginationLimits, RequestOptions, TokenPage},
};

/// API client for block on connector requests (`/v1/organizations/connector_request_blocks`).
#[derive(Clone)]
pub struct ConnectorRequestBlocksApi {
    resource: Resource,
}

impl ConnectorRequestBlocksApi {
    /// Create a client.
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::admin(client, &[beta_headers::CONNECTORS]),
        }
    }

    /// Get a block on connector requests.
    pub async fn get(
        &self,
        directory_connector_id: &str,
        params: Option<ConnectorRequestBlockGetParams>,
        options: Option<RequestOptions>,
    ) -> Result<ConnectorRequestBlock> {
        let path = route(
            "/organizations/connector_request_blocks/{}",
            &[directory_connector_id],
        )?;
        let path = with_query(&path, params.as_ref())?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// List block on connector requests, one page at a time.
    pub async fn list(
        &self,
        params: Option<ConnectorRequestBlockListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<ConnectorRequestBlock>> {
        self.resource
            .list(
                "/organizations/connector_request_blocks",
                params.as_ref(),
                options,
            )
            .await
    }

    /// Walk every page of block on connector requests, within the given limits.
    pub fn pages(
        &self,
        params: ConnectorRequestBlockListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<ConnectorRequestBlock>> {
        self.resource.pages(
            "/organizations/connector_request_blocks".to_owned(),
            params,
            limits,
            options,
        )
    }

    /// Let members ask for a connector again.
    pub async fn delete(
        &self,
        directory_connector_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeletedConnectorRequestBlock> {
        let path = route(
            "/organizations/connector_request_blocks/{}",
            &[directory_connector_id],
        )?;
        self.resource
            .request(HttpMethod::Delete, &path, options)
            .await
    }

    /// Block a connector. Waiting requests for it are denied, and no more can be made.
    pub async fn set(
        &self,
        directory_connector_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ConnectorRequestBlock> {
        let path = route(
            "/organizations/connector_request_blocks/{}",
            &[directory_connector_id],
        )?;
        self.resource
            .request(HttpMethod::Post, &path, options)
            .await
    }
}

/// API client for connector requests (`/v1/organizations/connector_requests`).
#[derive(Clone)]
pub struct ConnectorRequestsApi {
    resource: Resource,
}

impl ConnectorRequestsApi {
    /// Create a client.
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::admin(client, &[beta_headers::CONNECTORS]),
        }
    }

    /// Get a connector request.
    pub async fn get(
        &self,
        directory_connector_id: &str,
        params: Option<ConnectorRequestGetParams>,
        options: Option<RequestOptions>,
    ) -> Result<ConnectorRequest> {
        let path = route(
            "/organizations/connector_requests/{}",
            &[directory_connector_id],
        )?;
        let path = with_query(&path, params.as_ref())?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// List connector requests, one page at a time.
    pub async fn list(
        &self,
        params: Option<ConnectorRequestListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<ConnectorRequest>> {
        self.resource
            .list(
                "/organizations/connector_requests",
                params.as_ref(),
                options,
            )
            .await
    }

    /// Walk every page of connector requests, within the given limits.
    pub fn pages(
        &self,
        params: ConnectorRequestListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<ConnectorRequest>> {
        self.resource.pages(
            "/organizations/connector_requests".to_owned(),
            params,
            limits,
            options,
        )
    }

    /// Approve a request, which adds the connector.
    pub async fn approve(
        &self,
        directory_connector_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ConnectorRequest> {
        let path = route(
            "/organizations/connector_requests/{}/approve",
            &[directory_connector_id],
        )?;
        self.resource
            .request(HttpMethod::Post, &path, options)
            .await
    }

    /// Deny a request.
    pub async fn deny(
        &self,
        directory_connector_id: &str,
        request: ConnectorRequestDenyRequest,
        options: Option<RequestOptions>,
    ) -> Result<ConnectorRequest> {
        let path = route(
            "/organizations/connector_requests/{}/deny",
            &[directory_connector_id],
        )?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// List who asked for a connector, one page at a time.
    pub async fn requesters(
        &self,
        directory_connector_id: &str,
        params: Option<ConnectorRequesterListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<ConnectorRequestRequester>> {
        let path = route(
            "/organizations/connector_requests/{}/requesters",
            &[directory_connector_id],
        )?;
        self.resource.list(&path, params.as_ref(), options).await
    }

    /// Walk every page of `requesters`, within the given limits.
    pub fn requester_pages(
        &self,
        directory_connector_id: &str,
        params: ConnectorRequesterListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<ConnectorRequestRequester>> {
        let path = route(
            "/organizations/connector_requests/{}/requesters",
            &[directory_connector_id],
        )?;
        self.resource.pages(path, params, limits, options)
    }
}

/// API client for connectors (`/v1/organizations/connectors`).
#[derive(Clone)]
pub struct ConnectorsApi {
    resource: Resource,
}

impl ConnectorsApi {
    /// Create a client.
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::admin(client, &[beta_headers::CONNECTORS]),
        }
    }

    /// Get a connector.
    pub async fn get(
        &self,
        connector_id: &str,
        params: Option<ConnectorGetParams>,
        options: Option<RequestOptions>,
    ) -> Result<Connector> {
        let path = route("/organizations/connectors/{}", &[connector_id])?;
        let path = with_query(&path, params.as_ref())?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// List connectors, one page at a time.
    pub async fn list(
        &self,
        params: Option<ConnectorListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<Connector>> {
        self.resource
            .list("/organizations/connectors", params.as_ref(), options)
            .await
    }

    /// Walk every page of connectors, within the given limits.
    pub fn pages(
        &self,
        params: ConnectorListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<Connector>> {
        self.resource.pages(
            "/organizations/connectors".to_owned(),
            params,
            limits,
            options,
        )
    }

    /// List what each role may do with a connector, one page at a time.
    pub async fn rbac_roles(
        &self,
        connector_id: &str,
        params: Option<ConnectorRbacRoleListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<ConnectorRbacRole>> {
        let path = route("/organizations/connectors/{}/rbac_roles", &[connector_id])?;
        self.resource.list(&path, params.as_ref(), options).await
    }

    /// Walk every page of `rbac_roles`, within the given limits.
    pub fn rbac_role_pages(
        &self,
        connector_id: &str,
        params: ConnectorRbacRoleListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<ConnectorRbacRole>> {
        let path = route("/organizations/connectors/{}/rbac_roles", &[connector_id])?;
        self.resource.pages(path, params, limits, options)
    }
}
