//! Encryption keys and storage of Google Cloud projects.

use crate::{
    api::resource::{route, Resource},
    client::{beta_headers, Client},
    error::Result,
    models::organization::{GoogleDataControls, GoogleDataControlsUpdateRequest},
    types::{HttpMethod, RequestOptions},
};

/// API client for encryption keys and storage of Google Cloud projects
/// (`/v1/organizations/providers/google/projects/{project_number}/data_controls`).
#[derive(Clone)]
pub struct GoogleDataControlsApi {
    resource: Resource,
}

impl GoogleDataControlsApi {
    /// Create a client.
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::admin(client, &[beta_headers::GOOGLE_DATA_CONTROLS]),
        }
    }

    /// Get a project's data controls.
    pub async fn get(
        &self,
        project_number: &str,
        options: Option<RequestOptions>,
    ) -> Result<GoogleDataControls> {
        let path = route(
            "/organizations/providers/google/projects/{}/data_controls",
            &[project_number],
        )?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Change a project's data controls.
    ///
    /// The API refuses an Admin API key here with a 403. It takes an
    /// organization-scoped API key of a user or service account, which goes in
    /// [`Config::admin_key`](crate::Config::admin_key) too.
    pub async fn update(
        &self,
        project_number: &str,
        request: GoogleDataControlsUpdateRequest,
        options: Option<RequestOptions>,
    ) -> Result<GoogleDataControls> {
        let path = route(
            "/organizations/providers/google/projects/{}/data_controls",
            &[project_number],
        )?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }
}
