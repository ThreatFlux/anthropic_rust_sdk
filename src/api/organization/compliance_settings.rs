//! Compliance settings.

use crate::{
    api::resource::Resource,
    client::Client,
    error::Result,
    models::organization::{ComplianceSettings, ComplianceSettingsUpdateRequest},
    types::{HttpMethod, RequestOptions},
};

/// API client for compliance settings (`/v1/organizations/compliance_settings`).
#[derive(Clone)]
pub struct ComplianceSettingsApi {
    resource: Resource,
}

impl ComplianceSettingsApi {
    /// Create a client.
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::admin(client, &[]),
        }
    }

    /// Get the compliance settings.
    pub async fn get(&self, options: Option<RequestOptions>) -> Result<ComplianceSettings> {
        self.resource
            .request(
                HttpMethod::Get,
                "/organizations/compliance_settings",
                options,
            )
            .await
    }

    /// Switch the Compliance API on or off.
    pub async fn update(
        &self,
        request: ComplianceSettingsUpdateRequest,
        options: Option<RequestOptions>,
    ) -> Result<ComplianceSettings> {
        self.resource
            .send(
                HttpMethod::Post,
                "/organizations/compliance_settings",
                &request,
                options,
            )
            .await
    }
}
