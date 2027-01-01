//! Claude Academy.

use crate::{
    api::resource::Resource,
    client::Client,
    error::Result,
    models::organization::{AcademyEnrollment, AcademyEnrollmentListParams},
    types::{PageStream, PaginationLimits, RequestOptions, TokenPage},
};

/// API client for Claude Academy (`/v1/organizations/academy`).
#[derive(Clone)]
pub struct AcademyApi {
    resource: Resource,
}

impl AcademyApi {
    /// Create a client.
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::admin(client, &[]),
        }
    }

    /// Members' courses at Claude Academy.
    pub async fn enrollments(
        &self,
        params: Option<AcademyEnrollmentListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<AcademyEnrollment>> {
        self.resource
            .list(
                "/organizations/academy/enrollments",
                params.as_ref(),
                options,
            )
            .await
    }

    /// Walk every page of `enrollments`, within the given limits.
    pub fn enrollment_pages(
        &self,
        params: AcademyEnrollmentListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<AcademyEnrollment>> {
        self.resource.pages(
            "/organizations/academy/enrollments".to_owned(),
            params,
            limits,
            options,
        )
    }
}
