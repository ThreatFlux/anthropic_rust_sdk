//! MCP Tunnels API implementation (research preview).

use crate::{
    api::{
        resource::{route, Resource},
        utils::{build_query_path, build_token_page_query, token_pages},
    },
    client::{beta_headers, Client},
    error::Result,
    models::tunnel::{
        Tunnel, TunnelCertificate, TunnelCertificateCreateRequest, TunnelCertificateListResponse,
        TunnelCreateRequest, TunnelListParams, TunnelListResponse, TunnelRotateTokenRequest,
        TunnelToken,
    },
    types::{HttpMethod, PageStream, Pagination, PaginationLimits, RequestOptions},
};

/// API client for MCP tunnel management (`/v1/tunnels`).
#[derive(Clone)]
pub struct TunnelsApi {
    resource: Resource,
}

impl TunnelsApi {
    /// Create a client.
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::workspace(client, &[beta_headers::MCP_TUNNELS]),
        }
    }

    /// Create a tunnel. It carries no traffic until it has a certificate.
    pub async fn create(
        &self,
        request: TunnelCreateRequest,
        options: Option<RequestOptions>,
    ) -> Result<Tunnel> {
        self.resource
            .send(HttpMethod::Post, "/tunnels", &request, options)
            .await
    }

    /// Get a tunnel.
    pub async fn get(&self, tunnel_id: &str, options: Option<RequestOptions>) -> Result<Tunnel> {
        let path = route("/tunnels/{}", &[tunnel_id])?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// List tunnels, one page at a time.
    pub async fn list(
        &self,
        params: Option<TunnelListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TunnelListResponse> {
        let params = params.unwrap_or_default();
        let path = list_path(
            "/tunnels",
            params.pagination.as_ref(),
            params.include_archived,
        )?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Traverse tunnels lazily, page by page, with finite limits.
    pub fn pages(
        &self,
        mut params: TunnelListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<Tunnel>> {
        let api = self.clone();
        let pagination = params.pagination.take().unwrap_or_default();
        token_pages(limits, pagination, move |pagination| {
            let api = api.clone();
            let mut params = params.clone();
            params.pagination = Some(pagination);
            let options = options.clone();
            async move { api.list(Some(params), options).await }
        })
    }

    /// Archive a tunnel for good. Its certificates are archived too, and its token
    /// stops working.
    pub async fn archive(
        &self,
        tunnel_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<Tunnel> {
        let path = route("/tunnels/{}/archive", &[tunnel_id])?;
        self.resource
            .request(HttpMethod::Post, &path, options)
            .await
    }

    /// Read the tunnel's current connector token.
    pub async fn reveal_token(
        &self,
        tunnel_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<TunnelToken> {
        let path = route("/tunnels/{}/reveal_token", &[tunnel_id])?;
        self.resource
            .request(HttpMethod::Post, &path, options)
            .await
    }

    /// Replace the connector token. Open connections stay up; new ones need
    /// the returned token.
    pub async fn rotate_token(
        &self,
        tunnel_id: &str,
        request: TunnelRotateTokenRequest,
        options: Option<RequestOptions>,
    ) -> Result<TunnelToken> {
        let path = route("/tunnels/{}/rotate_token", &[tunnel_id])?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// Access certificates for a tunnel.
    pub fn certificates(&self, tunnel_id: impl Into<String>) -> TunnelCertificatesApi {
        TunnelCertificatesApi {
            resource: self.resource.clone(),
            tunnel_id: tunnel_id.into(),
        }
    }
}

/// API client for a tunnel's CA certificates
/// (`/v1/tunnels/{tunnel_id}/certificates`).
#[derive(Clone)]
pub struct TunnelCertificatesApi {
    resource: Resource,
    tunnel_id: String,
}

impl TunnelCertificatesApi {
    /// Register a CA certificate. A tunnel holds two that are not archived.
    pub async fn create(
        &self,
        request: TunnelCertificateCreateRequest,
        options: Option<RequestOptions>,
    ) -> Result<TunnelCertificate> {
        let path = route("/tunnels/{}/certificates", &[&self.tunnel_id])?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// Get a certificate.
    pub async fn get(
        &self,
        certificate_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<TunnelCertificate> {
        let path = route(
            "/tunnels/{}/certificates/{}",
            &[&self.tunnel_id, certificate_id],
        )?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// List certificates, one page at a time.
    pub async fn list(
        &self,
        pagination: Option<Pagination>,
        include_archived: Option<bool>,
        options: Option<RequestOptions>,
    ) -> Result<TunnelCertificateListResponse> {
        let path = list_path(
            &route("/tunnels/{}/certificates", &[&self.tunnel_id])?,
            pagination.as_ref(),
            include_archived,
        )?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Walk every page of certificates, within the given limits.
    pub fn pages(
        &self,
        pagination: Pagination,
        include_archived: Option<bool>,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<TunnelCertificate>> {
        let api = self.clone();
        token_pages(limits, pagination, move |pagination| {
            let api = api.clone();
            let options = options.clone();
            async move { api.list(Some(pagination), include_archived, options).await }
        })
    }

    /// Archive a certificate, which removes it from the trusted set.
    pub async fn archive(
        &self,
        certificate_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<TunnelCertificate> {
        let path = route(
            "/tunnels/{}/certificates/{}/archive",
            &[&self.tunnel_id, certificate_id],
        )?;
        self.resource
            .request(HttpMethod::Post, &path, options)
            .await
    }
}

fn list_path(
    path: &str,
    pagination: Option<&Pagination>,
    include_archived: Option<bool>,
) -> Result<String> {
    let mut query = build_token_page_query(pagination)?;
    if let Some(value) = include_archived {
        query.push(("include_archived".to_owned(), value.to_string()));
    }
    Ok(build_query_path(path, query))
}
