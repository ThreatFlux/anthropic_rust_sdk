//! RBAC groups and roles.

use crate::{
    api::resource::{route, Resource},
    client::Client,
    error::Result,
    models::organization::{
        DeletedRbacGroup, DeletedRbacGroupMember, RbacGroup, RbacGroupCreateRequest,
        RbacGroupListParams, RbacGroupMember, RbacGroupMemberAddRequest, RbacGroupMemberListParams,
        RbacGroupUpdateRequest, RbacRole, RbacRoleListParams, RbacRolePermission,
        RbacRolePermissionListParams,
    },
    types::{HttpMethod, PageStream, PaginationLimits, RequestOptions, TokenPage},
};

/// API client for group members (`/v1/organizations/rbac_groups/{rbac_group_id}/members`).
#[derive(Clone)]
pub struct RbacGroupMembersApi {
    resource: Resource,
    rbac_group_id: String,
}

impl RbacGroupMembersApi {
    /// Create a client for the RBAC group with the given ID.
    pub fn new(client: Client, rbac_group_id: impl Into<String>) -> Self {
        Self {
            resource: Resource::admin(client, &[]),
            rbac_group_id: rbac_group_id.into(),
        }
    }

    /// List group members, one page at a time.
    pub async fn list(
        &self,
        params: Option<RbacGroupMemberListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<RbacGroupMember>> {
        let path = route(
            "/organizations/rbac_groups/{}/members",
            &[&self.rbac_group_id],
        )?;
        self.resource.list(&path, params.as_ref(), options).await
    }

    /// Walk every page of group members, within the given limits.
    pub fn pages(
        &self,
        params: RbacGroupMemberListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<RbacGroupMember>> {
        let path = route(
            "/organizations/rbac_groups/{}/members",
            &[&self.rbac_group_id],
        )?;
        self.resource.pages(path, params, limits, options)
    }

    /// Add a user to the group.
    pub async fn add(
        &self,
        request: RbacGroupMemberAddRequest,
        options: Option<RequestOptions>,
    ) -> Result<RbacGroupMember> {
        let path = route(
            "/organizations/rbac_groups/{}/members",
            &[&self.rbac_group_id],
        )?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// Remove a user from the group.
    pub async fn remove(
        &self,
        user_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeletedRbacGroupMember> {
        let path = route(
            "/organizations/rbac_groups/{}/members/{}",
            &[&self.rbac_group_id, user_id],
        )?;
        self.resource
            .request(HttpMethod::Delete, &path, options)
            .await
    }
}

/// API client for RBAC groups (`/v1/organizations/rbac_groups`).
#[derive(Clone)]
pub struct RbacGroupsApi {
    resource: Resource,
}

impl RbacGroupsApi {
    /// Create a client.
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::admin(client, &[]),
        }
    }

    /// A group's members.
    pub fn members(&self, rbac_group_id: impl Into<String>) -> RbacGroupMembersApi {
        RbacGroupMembersApi::new(self.resource.client().clone(), rbac_group_id)
    }

    /// Create an RBAC group.
    pub async fn create(
        &self,
        request: RbacGroupCreateRequest,
        options: Option<RequestOptions>,
    ) -> Result<RbacGroup> {
        self.resource
            .send(
                HttpMethod::Post,
                "/organizations/rbac_groups",
                &request,
                options,
            )
            .await
    }

    /// Get an RBAC group.
    pub async fn get(
        &self,
        rbac_group_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<RbacGroup> {
        let path = route("/organizations/rbac_groups/{}", &[rbac_group_id])?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Update an RBAC group. Fields left out of the request keep their value.
    pub async fn update(
        &self,
        rbac_group_id: &str,
        request: RbacGroupUpdateRequest,
        options: Option<RequestOptions>,
    ) -> Result<RbacGroup> {
        let path = route("/organizations/rbac_groups/{}", &[rbac_group_id])?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// List RBAC groups, one page at a time.
    pub async fn list(
        &self,
        params: Option<RbacGroupListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<RbacGroup>> {
        self.resource
            .list("/organizations/rbac_groups", params.as_ref(), options)
            .await
    }

    /// Walk every page of RBAC groups, within the given limits.
    pub fn pages(
        &self,
        params: RbacGroupListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<RbacGroup>> {
        self.resource.pages(
            "/organizations/rbac_groups".to_owned(),
            params,
            limits,
            options,
        )
    }

    /// Delete an RBAC group.
    pub async fn delete(
        &self,
        rbac_group_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeletedRbacGroup> {
        let path = route("/organizations/rbac_groups/{}", &[rbac_group_id])?;
        self.resource
            .request(HttpMethod::Delete, &path, options)
            .await
    }
}

/// API client for RBAC roles (`/v1/organizations/rbac_roles`).
#[derive(Clone)]
pub struct RbacRolesApi {
    resource: Resource,
}

impl RbacRolesApi {
    /// Create a client.
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::admin(client, &[]),
        }
    }

    /// List a role's permissions, one page at a time.
    pub async fn permissions(
        &self,
        rbac_role_id: &str,
        params: Option<RbacRolePermissionListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<RbacRolePermission>> {
        let path = route("/organizations/rbac_roles/{}/permissions", &[rbac_role_id])?;
        self.resource.list(&path, params.as_ref(), options).await
    }

    /// Walk every page of `permissions`, within the given limits.
    pub fn permission_pages(
        &self,
        rbac_role_id: &str,
        params: RbacRolePermissionListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<RbacRolePermission>> {
        let path = route("/organizations/rbac_roles/{}/permissions", &[rbac_role_id])?;
        self.resource.pages(path, params, limits, options)
    }

    /// Get an RBAC role.
    pub async fn get(
        &self,
        rbac_role_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<RbacRole> {
        let path = route("/organizations/rbac_roles/{}", &[rbac_role_id])?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// List RBAC roles, one page at a time.
    pub async fn list(
        &self,
        params: Option<RbacRoleListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<RbacRole>> {
        self.resource
            .list("/organizations/rbac_roles", params.as_ref(), options)
            .await
    }

    /// Walk every page of RBAC roles, within the given limits.
    pub fn pages(
        &self,
        params: RbacRoleListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<RbacRole>> {
        self.resource.pages(
            "/organizations/rbac_roles".to_owned(),
            params,
            limits,
            options,
        )
    }
}
