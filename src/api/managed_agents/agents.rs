//! Agents and their versions.

use crate::{
    api::resource::{route, with_query, Resource},
    client::{beta_headers, Client},
    error::Result,
    models::managed_agents::{
        Agent, AgentCreateRequest, AgentGetParams, AgentListParams, AgentUpdateRequest,
        AgentVersionListParams,
    },
    types::{HttpMethod, PageStream, PaginationLimits, RequestOptions, TokenPage},
};

/// API client for agents (`/v1/agents`).
#[derive(Clone)]
pub struct AgentsApi {
    resource: Resource,
}

impl AgentsApi {
    /// Create a client.
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::workspace(client, &[beta_headers::MANAGED_AGENTS]),
        }
    }

    /// An agent's versions.
    pub fn versions(&self, agent_id: impl Into<String>) -> AgentVersionsApi {
        AgentVersionsApi::new(self.resource.client().clone(), agent_id)
    }

    /// Create an agent.
    pub async fn create(
        &self,
        request: AgentCreateRequest,
        options: Option<RequestOptions>,
    ) -> Result<Agent> {
        self.resource
            .send(HttpMethod::Post, "/agents", &request, options)
            .await
    }

    /// Get the latest version of an agent.
    pub async fn get(&self, agent_id: &str, options: Option<RequestOptions>) -> Result<Agent> {
        let path = route("/agents/{}", &[agent_id])?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Get one version of an agent.
    pub async fn get_version(
        &self,
        agent_id: &str,
        version: i64,
        options: Option<RequestOptions>,
    ) -> Result<Agent> {
        let path = route("/agents/{}", &[agent_id])?;
        let path = with_query(&path, Some(&AgentGetParams::new().version(version)))?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Update an agent, which creates a new version of it.
    pub async fn update(
        &self,
        agent_id: &str,
        request: AgentUpdateRequest,
        options: Option<RequestOptions>,
    ) -> Result<Agent> {
        let path = route("/agents/{}", &[agent_id])?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// List agents, one page at a time.
    pub async fn list(
        &self,
        params: Option<AgentListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<Agent>> {
        self.resource
            .list("/agents", params.as_ref(), options)
            .await
    }

    /// Walk every page of agents, within the given limits.
    pub fn pages(
        &self,
        params: AgentListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<Agent>> {
        self.resource
            .pages("/agents".to_owned(), params, limits, options)
    }

    /// Archive an agent.
    pub async fn archive(&self, agent_id: &str, options: Option<RequestOptions>) -> Result<Agent> {
        let path = route("/agents/{}/archive", &[agent_id])?;
        self.resource
            .request(HttpMethod::Post, &path, options)
            .await
    }
}

/// API client for agent versions (`/v1/agents/{agent_id}/versions`).
#[derive(Clone)]
pub struct AgentVersionsApi {
    resource: Resource,
    agent_id: String,
}

impl AgentVersionsApi {
    /// Create a client for the agent with the given ID.
    pub fn new(client: Client, agent_id: impl Into<String>) -> Self {
        Self {
            resource: Resource::workspace(client, &[beta_headers::MANAGED_AGENTS]),
            agent_id: agent_id.into(),
        }
    }

    /// List an agent's versions, one page at a time.
    pub async fn list(
        &self,
        params: Option<AgentVersionListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<Agent>> {
        let path = route("/agents/{}/versions", &[&self.agent_id])?;
        self.resource.list(&path, params.as_ref(), options).await
    }

    /// Walk every page of agent versions, within the given limits.
    pub fn pages(
        &self,
        params: AgentVersionListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<Agent>> {
        let path = route("/agents/{}/versions", &[&self.agent_id])?;
        self.resource.pages(path, params, limits, options)
    }
}
