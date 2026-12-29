//! The IP allowlist.

use crate::{
    api::resource::Resource,
    client::{beta_headers, Client},
    error::Result,
    models::organization::{IpAllowlist, IpAllowlistUpdateRequest},
    types::{HttpMethod, RequestOptions},
};

/// API client for IP allowlists (`/v1/organizations/ip_allowlist`).
#[derive(Clone)]
pub struct IpAllowlistApi {
    resource: Resource,
}

impl IpAllowlistApi {
    /// Create a client.
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::admin(client, &[beta_headers::IP_ALLOWLIST]),
        }
    }

    /// Get the IP allowlist.
    pub async fn get(&self, options: Option<RequestOptions>) -> Result<IpAllowlist> {
        self.resource
            .request(HttpMethod::Get, "/organizations/ip_allowlist", options)
            .await
    }

    /// Replace the IP allowlist.
    pub async fn update(
        &self,
        request: IpAllowlistUpdateRequest,
        options: Option<RequestOptions>,
    ) -> Result<IpAllowlist> {
        self.resource
            .send(
                HttpMethod::Post,
                "/organizations/ip_allowlist",
                &request,
                options,
            )
            .await
    }
}
