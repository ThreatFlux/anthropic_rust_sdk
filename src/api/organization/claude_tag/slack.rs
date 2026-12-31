//! Slack channels and workspaces.

use crate::api::resource::{route, with_query, Resource};
use crate::client::{beta_headers, Client};
use crate::error::Result;
use crate::models::organization::{
    ClaudeTagSlackChannel, ClaudeTagSlackChannelCreateRequest, ClaudeTagSlackChannelGetParams,
    ClaudeTagSlackChannelListParams, ClaudeTagSlackChannelUpdateRequest, ClaudeTagSlackWorkspace,
    ClaudeTagSlackWorkspaceGetParams, ClaudeTagSlackWorkspaceListParams,
    ClaudeTagSlackWorkspaceUpdateRequest, DeletedClaudeTagSlackChannel,
};
use crate::types::{HttpMethod, PageStream, PaginationLimits, RequestOptions, TokenPage};

/// API client for Slack channels (`/v1/organizations/claude_tag/slack_channels`).
#[derive(Clone)]
pub struct ClaudeTagSlackChannelsApi {
    resource: Resource,
}

impl ClaudeTagSlackChannelsApi {
    /// Create a client.
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::admin(client, &[beta_headers::CLAUDE_TAG]),
        }
    }

    /// Set up a channel that exists in Slack, or return it if it is set up already.
    pub async fn create(
        &self,
        request: ClaudeTagSlackChannelCreateRequest,
        options: Option<RequestOptions>,
    ) -> Result<ClaudeTagSlackChannel> {
        self.resource
            .send(
                HttpMethod::Post,
                "/organizations/claude_tag/slack_channels",
                &request,
                options,
            )
            .await
    }

    /// Get a Slack channel.
    pub async fn get(
        &self,
        id: &str,
        params: Option<ClaudeTagSlackChannelGetParams>,
        options: Option<RequestOptions>,
    ) -> Result<ClaudeTagSlackChannel> {
        let path = route("/organizations/claude_tag/slack_channels/{}", &[id])?;
        let path = with_query(&path, params.as_ref())?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Update a Slack channel. Fields left out of the request keep their value.
    pub async fn update(
        &self,
        id: &str,
        request: ClaudeTagSlackChannelUpdateRequest,
        options: Option<RequestOptions>,
    ) -> Result<ClaudeTagSlackChannel> {
        let path = route("/organizations/claude_tag/slack_channels/{}", &[id])?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// List Slack channels, one page at a time.
    pub async fn list(
        &self,
        params: ClaudeTagSlackChannelListParams,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<ClaudeTagSlackChannel>> {
        self.resource
            .list(
                "/organizations/claude_tag/slack_channels",
                Some(&params),
                options,
            )
            .await
    }

    /// Walk every page of Slack channels, within the given limits.
    pub fn pages(
        &self,
        params: ClaudeTagSlackChannelListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<ClaudeTagSlackChannel>> {
        self.resource.pages(
            "/organizations/claude_tag/slack_channels".to_owned(),
            params,
            limits,
            options,
        )
    }

    /// Remove a channel, but not from Slack itself.
    ///
    /// Its settings, targets, sessions, memory, routines and artifacts are deleted
    /// for good. The API refuses this while `enabled` is `true` for the channel, so
    /// set it to `false` first.
    pub async fn delete(
        &self,
        id: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeletedClaudeTagSlackChannel> {
        let path = route("/organizations/claude_tag/slack_channels/{}", &[id])?;
        self.resource
            .request(HttpMethod::Delete, &path, options)
            .await
    }
}

/// API client for Slack workspaces (`/v1/organizations/claude_tag/slack_workspaces`).
#[derive(Clone)]
pub struct ClaudeTagSlackWorkspacesApi {
    resource: Resource,
}

impl ClaudeTagSlackWorkspacesApi {
    /// Create a client.
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::admin(client, &[beta_headers::CLAUDE_TAG]),
        }
    }

    /// Get a Slack workspace.
    pub async fn get(
        &self,
        id: &str,
        params: Option<ClaudeTagSlackWorkspaceGetParams>,
        options: Option<RequestOptions>,
    ) -> Result<ClaudeTagSlackWorkspace> {
        let path = route("/organizations/claude_tag/slack_workspaces/{}", &[id])?;
        let path = with_query(&path, params.as_ref())?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Update a Slack workspace. Fields left out of the request keep their value.
    pub async fn update(
        &self,
        id: &str,
        request: ClaudeTagSlackWorkspaceUpdateRequest,
        options: Option<RequestOptions>,
    ) -> Result<ClaudeTagSlackWorkspace> {
        let path = route("/organizations/claude_tag/slack_workspaces/{}", &[id])?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// List Slack workspaces, one page at a time.
    pub async fn list(
        &self,
        params: Option<ClaudeTagSlackWorkspaceListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<ClaudeTagSlackWorkspace>> {
        self.resource
            .list(
                "/organizations/claude_tag/slack_workspaces",
                params.as_ref(),
                options,
            )
            .await
    }

    /// Walk every page of Slack workspaces, within the given limits.
    pub fn pages(
        &self,
        params: ClaudeTagSlackWorkspaceListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<ClaudeTagSlackWorkspace>> {
        self.resource.pages(
            "/organizations/claude_tag/slack_workspaces".to_owned(),
            params,
            limits,
            options,
        )
    }
}
