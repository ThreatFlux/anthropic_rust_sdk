//! Tags of claude.ai projects.

use crate::{
    api::resource::{route, Resource},
    client::{beta_headers, Client},
    error::Result,
    models::organization::{
        ProjectTagKey, ProjectTagKeyListParams, ProjectTagValue, ProjectTagValueCreateRequest,
        ProjectTagValueListParams, ProjectTags, ProjectTagsUpdateRequest,
    },
    types::{HttpMethod, PageStream, PaginationLimits, RequestOptions, TokenPage},
};

/// API client for the tags of claude.ai projects (`/v1/organizations/apps`).
#[derive(Clone)]
pub struct ProjectTagsApi {
    resource: Resource,
}

impl ProjectTagsApi {
    /// Create a client.
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::admin(client, &[beta_headers::PROJECT_TAGS]),
        }
    }

    /// Get a tag key.
    pub async fn get_key(
        &self,
        project_tag_key_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ProjectTagKey> {
        let path = route(
            "/organizations/apps/project_tag_keys/{}",
            &[project_tag_key_id],
        )?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// List tag keys, one page at a time.
    pub async fn list_keys(
        &self,
        params: Option<ProjectTagKeyListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<ProjectTagKey>> {
        self.resource
            .list(
                "/organizations/apps/project_tag_keys",
                params.as_ref(),
                options,
            )
            .await
    }

    /// Walk every page of `list_keys`, within the given limits.
    pub fn key_pages(
        &self,
        params: ProjectTagKeyListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<ProjectTagKey>> {
        self.resource.pages(
            "/organizations/apps/project_tag_keys".to_owned(),
            params,
            limits,
            options,
        )
    }

    /// Add a value to a tag key.
    pub async fn create_value(
        &self,
        project_tag_key_id: &str,
        request: ProjectTagValueCreateRequest,
        options: Option<RequestOptions>,
    ) -> Result<ProjectTagValue> {
        let path = route(
            "/organizations/apps/project_tag_keys/{}/values",
            &[project_tag_key_id],
        )?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// List the values of a tag key, one page at a time.
    pub async fn list_values(
        &self,
        project_tag_key_id: &str,
        params: Option<ProjectTagValueListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<ProjectTagValue>> {
        let path = route(
            "/organizations/apps/project_tag_keys/{}/values",
            &[project_tag_key_id],
        )?;
        self.resource.list(&path, params.as_ref(), options).await
    }

    /// Walk every page of `list_values`, within the given limits.
    pub fn value_pages(
        &self,
        project_tag_key_id: &str,
        params: ProjectTagValueListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<ProjectTagValue>> {
        let path = route(
            "/organizations/apps/project_tag_keys/{}/values",
            &[project_tag_key_id],
        )?;
        self.resource.pages(path, params, limits, options)
    }

    /// Get a project's tags.
    pub async fn get_tags(
        &self,
        claude_project_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ProjectTags> {
        let path = route("/organizations/apps/projects/{}/tags", &[claude_project_id])?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Change a project's tags. A `None` value removes the tag.
    pub async fn update_tags(
        &self,
        claude_project_id: &str,
        request: ProjectTagsUpdateRequest,
        options: Option<RequestOptions>,
    ) -> Result<ProjectTags> {
        let path = route("/organizations/apps/projects/{}/tags", &[claude_project_id])?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }
}
