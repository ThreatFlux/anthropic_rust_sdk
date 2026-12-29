//! Workspace Admin API implementation

use crate::{
    api::{
        resource::{add_betas, route, Resource},
        utils::{create_default_pagination, id_cursor},
    },
    client::{beta_headers, Client},
    error::Result,
    models::admin::{
        InferenceDataPrivacy, Workspace, WorkspaceCreateRequest, WorkspaceListParams,
        WorkspaceListResponse, WorkspaceMember, WorkspaceMemberCreateRequest,
        WorkspaceMemberDeleteResponse, WorkspaceMemberListParams, WorkspaceMemberListResponse,
        WorkspaceMemberUpdateRequest, WorkspaceUpdateRequest,
    },
    types::{HttpMethod, Pagination, RequestOptions},
};

/// Add the header that a request with `inference_data_privacy` needs.
fn privacy_options(
    privacy: Option<&InferenceDataPrivacy>,
    options: Option<RequestOptions>,
) -> Option<RequestOptions> {
    match privacy {
        Some(_) => add_betas(options, &[beta_headers::ENTERPRISE_FRONTIER_SAFEGUARDS]),
        None => options,
    }
}

/// API client for Workspace admin endpoints
#[derive(Clone)]
pub struct WorkspaceApi {
    resource: Resource,
}

impl WorkspaceApi {
    /// Create a new Workspace API client
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::admin(client, &[]),
        }
    }

    /// List workspaces
    pub async fn list(
        &self,
        pagination: Option<Pagination>,
        options: Option<RequestOptions>,
    ) -> Result<WorkspaceListResponse> {
        let params = pagination
            .map(WorkspaceListParams::from)
            .unwrap_or_default();
        self.list_with_params(params, options).await
    }

    /// List workspaces with full query controls.
    pub async fn list_with_params(
        &self,
        params: WorkspaceListParams,
        options: Option<RequestOptions>,
    ) -> Result<WorkspaceListResponse> {
        self.resource
            .list("/organizations/workspaces", Some(&params), options)
            .await
    }

    /// Get a specific workspace
    pub async fn get(
        &self,
        workspace_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<Workspace> {
        let path = route("/organizations/workspaces/{}", &[workspace_id])?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Create a new workspace
    pub async fn create(
        &self,
        request: WorkspaceCreateRequest,
        options: Option<RequestOptions>,
    ) -> Result<Workspace> {
        let options = privacy_options(request.inference_data_privacy.as_ref(), options);
        self.resource
            .send(
                HttpMethod::Post,
                "/organizations/workspaces",
                &request,
                options,
            )
            .await
    }

    /// Update a workspace
    pub async fn update(
        &self,
        workspace_id: &str,
        request: WorkspaceUpdateRequest,
        options: Option<RequestOptions>,
    ) -> Result<Workspace> {
        let path = route("/organizations/workspaces/{}", &[workspace_id])?;
        let options = privacy_options(request.inference_data_privacy.as_ref(), options);
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// Delete a workspace
    #[deprecated(note = "not in the API reference; use `archive`")]
    pub async fn delete(&self, workspace_id: &str, options: Option<RequestOptions>) -> Result<()> {
        let path = route("/organizations/workspaces/{}", &[workspace_id])?;
        let _: serde_json::Value = self
            .resource
            .request(HttpMethod::Delete, &path, options)
            .await?;
        Ok(())
    }

    /// Archive a workspace
    pub async fn archive(
        &self,
        workspace_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<Workspace> {
        let path = route("/organizations/workspaces/{}/archive", &[workspace_id])?;
        self.resource
            .request(HttpMethod::Post, &path, options)
            .await
    }

    /// Restore an archived workspace
    #[deprecated(note = "not in the API reference, which has no way to undo an archive")]
    pub async fn restore(
        &self,
        workspace_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<Workspace> {
        let path = route("/organizations/workspaces/{}/restore", &[workspace_id])?;
        self.resource
            .request(HttpMethod::Post, &path, options)
            .await
    }

    /// List members in a workspace.
    pub async fn list_members(
        &self,
        workspace_id: &str,
        pagination: Option<Pagination>,
        options: Option<RequestOptions>,
    ) -> Result<WorkspaceMemberListResponse> {
        let params = pagination
            .map(WorkspaceMemberListParams::from)
            .unwrap_or_default();

        self.list_members_with_params(workspace_id, params, options)
            .await
    }

    /// List members in a workspace with full query controls.
    pub async fn list_members_with_params(
        &self,
        workspace_id: &str,
        params: WorkspaceMemberListParams,
        options: Option<RequestOptions>,
    ) -> Result<WorkspaceMemberListResponse> {
        let path = route("/organizations/workspaces/{}/members", &[workspace_id])?;
        self.resource.list(&path, Some(&params), options).await
    }

    /// Get a specific workspace member.
    pub async fn get_member(
        &self,
        workspace_id: &str,
        user_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<WorkspaceMember> {
        let path = route(
            "/organizations/workspaces/{}/members/{}",
            &[workspace_id, user_id],
        )?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Add a user to a workspace.
    pub async fn add_member(
        &self,
        workspace_id: &str,
        request: WorkspaceMemberCreateRequest,
        options: Option<RequestOptions>,
    ) -> Result<WorkspaceMember> {
        let path = route("/organizations/workspaces/{}/members", &[workspace_id])?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// Update a workspace member role.
    pub async fn update_member(
        &self,
        workspace_id: &str,
        user_id: &str,
        request: WorkspaceMemberUpdateRequest,
        options: Option<RequestOptions>,
    ) -> Result<WorkspaceMember> {
        let path = route(
            "/organizations/workspaces/{}/members/{}",
            &[workspace_id, user_id],
        )?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// Remove a user from a workspace.
    pub async fn remove_member(
        &self,
        workspace_id: &str,
        user_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<WorkspaceMemberDeleteResponse> {
        let path = route(
            "/organizations/workspaces/{}/members/{}",
            &[workspace_id, user_id],
        )?;
        self.resource
            .request(HttpMethod::Delete, &path, options)
            .await
    }

    /// List all workspaces (convenience method)
    pub async fn list_all(&self, options: Option<RequestOptions>) -> Result<Vec<Workspace>> {
        let mut all_workspaces = Vec::new();
        let mut after = None;

        loop {
            let pagination = create_default_pagination(after);
            let response = self.list(Some(pagination), options.clone()).await?;

            all_workspaces.extend(response.data);

            match id_cursor(response.has_more, response.last_id)? {
                Some(cursor) => after = Some(cursor),
                None => break,
            }
        }

        Ok(all_workspaces)
    }

    /// List all members in a workspace (convenience method).
    pub async fn list_all_members(
        &self,
        workspace_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<Vec<WorkspaceMember>> {
        let mut all_members = Vec::new();
        let mut after = None;

        loop {
            let pagination = create_default_pagination(after);
            let response = self
                .list_members(workspace_id, Some(pagination), options.clone())
                .await?;

            all_members.extend(response.data);

            match id_cursor(response.has_more, response.last_id)? {
                Some(cursor) => after = Some(cursor),
                None => break,
            }
        }

        Ok(all_members)
    }
}
