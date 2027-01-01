//! Memory stores, memories and their history.

use crate::{
    api::resource::{route, with_query, Resource},
    client::{beta_headers, Client},
    error::Result,
    models::managed_agents::{
        DeletedMemory, DeletedMemoryStore, Memory, MemoryCreateParams, MemoryCreateRequest,
        MemoryDeleteParams, MemoryGetParams, MemoryListItem, MemoryListParams, MemoryStore,
        MemoryStoreCreateRequest, MemoryStoreListParams, MemoryStoreUpdateRequest,
        MemoryUpdateParams, MemoryUpdateRequest, MemoryVersion, MemoryVersionGetParams,
        MemoryVersionListParams,
    },
    types::{HttpMethod, PageStream, PaginationLimits, RequestOptions, TokenPage},
};

/// API client for memories (`/v1/memory_stores/{memory_store_id}/memories`).
#[derive(Clone)]
pub struct MemoriesApi {
    resource: Resource,
    memory_store_id: String,
}

impl MemoriesApi {
    /// Create a client for the memory store with the given ID.
    pub fn new(client: Client, memory_store_id: impl Into<String>) -> Self {
        Self {
            resource: Resource::workspace(client, &[beta_headers::AGENT_MEMORY]),
            memory_store_id: memory_store_id.into(),
        }
    }

    /// Create a memory.
    pub async fn create(
        &self,
        request: MemoryCreateRequest,
        params: Option<MemoryCreateParams>,
        options: Option<RequestOptions>,
    ) -> Result<Memory> {
        let path = route("/memory_stores/{}/memories", &[&self.memory_store_id])?;
        let path = with_query(&path, params.as_ref())?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// Get a memory.
    pub async fn get(
        &self,
        memory_id: &str,
        params: Option<MemoryGetParams>,
        options: Option<RequestOptions>,
    ) -> Result<Memory> {
        let path = route(
            "/memory_stores/{}/memories/{}",
            &[&self.memory_store_id, memory_id],
        )?;
        let path = with_query(&path, params.as_ref())?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Update a memory. Fields left out of the request keep their value.
    pub async fn update(
        &self,
        memory_id: &str,
        request: MemoryUpdateRequest,
        params: Option<MemoryUpdateParams>,
        options: Option<RequestOptions>,
    ) -> Result<Memory> {
        let path = route(
            "/memory_stores/{}/memories/{}",
            &[&self.memory_store_id, memory_id],
        )?;
        let path = with_query(&path, params.as_ref())?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// List memories, one page at a time.
    pub async fn list(
        &self,
        params: Option<MemoryListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<MemoryListItem>> {
        let path = route("/memory_stores/{}/memories", &[&self.memory_store_id])?;
        self.resource.list(&path, params.as_ref(), options).await
    }

    /// Walk every page of memories, within the given limits.
    pub fn pages(
        &self,
        params: MemoryListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<MemoryListItem>> {
        let path = route("/memory_stores/{}/memories", &[&self.memory_store_id])?;
        self.resource.pages(path, params, limits, options)
    }

    /// Delete a memory.
    pub async fn delete(
        &self,
        memory_id: &str,
        params: Option<MemoryDeleteParams>,
        options: Option<RequestOptions>,
    ) -> Result<DeletedMemory> {
        let path = route(
            "/memory_stores/{}/memories/{}",
            &[&self.memory_store_id, memory_id],
        )?;
        let path = with_query(&path, params.as_ref())?;
        self.resource
            .request(HttpMethod::Delete, &path, options)
            .await
    }
}

/// API client for memory stores (`/v1/memory_stores`).
#[derive(Clone)]
pub struct MemoryStoresApi {
    resource: Resource,
}

impl MemoryStoresApi {
    /// Create a client.
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::workspace(client, &[beta_headers::AGENT_MEMORY]),
        }
    }

    /// A store's memories.
    pub fn memories(&self, memory_store_id: impl Into<String>) -> MemoriesApi {
        MemoriesApi::new(self.resource.client().clone(), memory_store_id)
    }

    /// The history of a store's memories.
    pub fn versions(&self, memory_store_id: impl Into<String>) -> MemoryVersionsApi {
        MemoryVersionsApi::new(self.resource.client().clone(), memory_store_id)
    }

    /// Create a memory store.
    pub async fn create(
        &self,
        request: MemoryStoreCreateRequest,
        options: Option<RequestOptions>,
    ) -> Result<MemoryStore> {
        self.resource
            .send(HttpMethod::Post, "/memory_stores", &request, options)
            .await
    }

    /// Get a memory store.
    pub async fn get(
        &self,
        memory_store_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<MemoryStore> {
        let path = route("/memory_stores/{}", &[memory_store_id])?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Update a memory store. Fields left out of the request keep their value.
    pub async fn update(
        &self,
        memory_store_id: &str,
        request: MemoryStoreUpdateRequest,
        options: Option<RequestOptions>,
    ) -> Result<MemoryStore> {
        let path = route("/memory_stores/{}", &[memory_store_id])?;
        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// List memory stores, one page at a time.
    pub async fn list(
        &self,
        params: Option<MemoryStoreListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<MemoryStore>> {
        self.resource
            .list("/memory_stores", params.as_ref(), options)
            .await
    }

    /// Walk every page of memory stores, within the given limits.
    pub fn pages(
        &self,
        params: MemoryStoreListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<MemoryStore>> {
        self.resource
            .pages("/memory_stores".to_owned(), params, limits, options)
    }

    /// Delete a memory store.
    pub async fn delete(
        &self,
        memory_store_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeletedMemoryStore> {
        let path = route("/memory_stores/{}", &[memory_store_id])?;
        self.resource
            .request(HttpMethod::Delete, &path, options)
            .await
    }

    /// Archive a memory store.
    pub async fn archive(
        &self,
        memory_store_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<MemoryStore> {
        let path = route("/memory_stores/{}/archive", &[memory_store_id])?;
        self.resource
            .request(HttpMethod::Post, &path, options)
            .await
    }
}

/// API client for memory versions (`/v1/memory_stores/{memory_store_id}/memory_versions`).
#[derive(Clone)]
pub struct MemoryVersionsApi {
    resource: Resource,
    memory_store_id: String,
}

impl MemoryVersionsApi {
    /// Create a client for the memory store with the given ID.
    pub fn new(client: Client, memory_store_id: impl Into<String>) -> Self {
        Self {
            resource: Resource::workspace(client, &[beta_headers::AGENT_MEMORY]),
            memory_store_id: memory_store_id.into(),
        }
    }

    /// Get a memory version.
    pub async fn get(
        &self,
        memory_version_id: &str,
        params: Option<MemoryVersionGetParams>,
        options: Option<RequestOptions>,
    ) -> Result<MemoryVersion> {
        let path = route(
            "/memory_stores/{}/memory_versions/{}",
            &[&self.memory_store_id, memory_version_id],
        )?;
        let path = with_query(&path, params.as_ref())?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// List memory versions, one page at a time.
    pub async fn list(
        &self,
        params: Option<MemoryVersionListParams>,
        options: Option<RequestOptions>,
    ) -> Result<TokenPage<MemoryVersion>> {
        let path = route(
            "/memory_stores/{}/memory_versions",
            &[&self.memory_store_id],
        )?;
        self.resource.list(&path, params.as_ref(), options).await
    }

    /// Walk every page of memory versions, within the given limits.
    pub fn pages(
        &self,
        params: MemoryVersionListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<MemoryVersion>> {
        let path = route(
            "/memory_stores/{}/memory_versions",
            &[&self.memory_store_id],
        )?;
        self.resource.pages(path, params, limits, options)
    }

    /// Remove the content of a version for good. The record of the change stays.
    pub async fn redact(
        &self,
        memory_version_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<MemoryVersion> {
        let path = route(
            "/memory_stores/{}/memory_versions/{}/redact",
            &[&self.memory_store_id, memory_version_id],
        )?;
        self.resource
            .request(HttpMethod::Post, &path, options)
            .await
    }
}
