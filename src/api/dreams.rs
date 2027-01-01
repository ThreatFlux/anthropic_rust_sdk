//! Dreams (research preview).

use crate::{
    api::{
        resource::{route, Resource},
        utils::{build_query_path, build_token_page_query, token_pages},
    },
    client::{beta_headers, Client},
    error::Result,
    models::dream::{Dream, DreamCreateRequest, DreamListParams, DreamListResponse},
    types::{HttpMethod, PageStream, PaginationLimits, RequestOptions},
};

/// API client for dreams (`/v1/dreams`).
#[derive(Clone)]
pub struct DreamsApi {
    resource: Resource,
}

impl DreamsApi {
    /// Create a client.
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::workspace(client, &[beta_headers::DREAMING]),
        }
    }

    /// Start a dream. Poll it with [`get`](Self::get) until it ends.
    pub async fn create(
        &self,
        request: DreamCreateRequest,
        options: Option<RequestOptions>,
    ) -> Result<Dream> {
        self.resource
            .send(HttpMethod::Post, "/dreams", &request, options)
            .await
    }

    /// List dreams, one page at a time.
    pub async fn list(
        &self,
        params: Option<DreamListParams>,
        options: Option<RequestOptions>,
    ) -> Result<DreamListResponse> {
        let params = params.unwrap_or_default();
        let mut query = build_token_page_query(params.pagination.as_ref())?;
        if let Some(value) = params.created_at_gt {
            query.push(("created_at[gt]".to_owned(), value));
        }
        if let Some(value) = params.created_at_lt {
            query.push(("created_at[lt]".to_owned(), value));
        }
        if let Some(value) = params.include_archived {
            query.push(("include_archived".to_owned(), value.to_string()));
        }
        for status in params.statuses {
            query.push(("statuses[]".to_owned(), status.to_string()));
        }
        let path = build_query_path("/dreams", query);
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// List Dreams with the SDK's standard pagination only.
    pub async fn list_paginated(
        &self,
        pagination: Option<crate::types::Pagination>,
        options: Option<RequestOptions>,
    ) -> Result<DreamListResponse> {
        self.list(
            Some(DreamListParams {
                pagination,
                ..Default::default()
            }),
            options,
        )
        .await
    }

    /// Get a dream.
    pub async fn get(&self, dream_id: &str, options: Option<RequestOptions>) -> Result<Dream> {
        let path = route("/dreams/{}", &[dream_id])?;
        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Traverse Dreams lazily, page by page, with finite limits.
    pub fn pages(
        &self,
        mut params: DreamListParams,
        limits: PaginationLimits,
        options: Option<RequestOptions>,
    ) -> Result<PageStream<Dream>> {
        let api = self.clone();
        let pagination = params.pagination.take().unwrap_or_default();
        token_pages(limits, pagination, move |pagination| {
            let api = api.clone();
            let mut params = params.clone();
            params.pagination = Some(pagination);
            let options = options.clone();
            async move { api.list(Some(params), options).await }
        })
    }

    /// Archive a dream that has ended. This cannot be undone.
    pub async fn archive(&self, dream_id: &str, options: Option<RequestOptions>) -> Result<Dream> {
        let path = route("/dreams/{}/archive", &[dream_id])?;
        self.resource
            .request(HttpMethod::Post, &path, options)
            .await
    }

    /// Cancel a dream that is pending or running.
    pub async fn cancel(&self, dream_id: &str, options: Option<RequestOptions>) -> Result<Dream> {
        let path = route("/dreams/{}/cancel", &[dream_id])?;
        self.resource
            .request(HttpMethod::Post, &path, options)
            .await
    }
}
