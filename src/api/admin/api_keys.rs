//! API Keys Admin API implementation

use crate::{
    api::{
        resource::{route, Resource},
        utils::id_cursor,
    },
    client::Client,
    error::{AnthropicError, Result},
    models::admin::{
        ApiKey, ApiKeyCreateRequest, ApiKeyListParams, ApiKeyListResponse, ApiKeyUpdateRequest,
    },
    types::{HttpMethod, Pagination, RequestOptions},
};

/// API client for API Keys admin endpoints
#[derive(Clone)]
pub struct ApiKeysApi {
    resource: Resource,
}

impl ApiKeysApi {
    /// Create a new API Keys API client
    pub fn new(client: Client) -> Self {
        Self {
            resource: Resource::admin(client, &[]),
        }
    }

    /// List API keys
    pub async fn list(
        &self,
        workspace_id: Option<&str>,
        pagination: Option<Pagination>,
        options: Option<RequestOptions>,
    ) -> Result<ApiKeyListResponse> {
        let mut params = pagination.map(ApiKeyListParams::from).unwrap_or_default();
        params.workspace_id = workspace_id.map(str::to_owned);
        self.list_with_params(params, options).await
    }

    /// List API keys with full Admin API filters.
    pub async fn list_with_params(
        &self,
        params: ApiKeyListParams,
        options: Option<RequestOptions>,
    ) -> Result<ApiKeyListResponse> {
        self.resource
            .list("/organizations/api_keys", Some(&params), options)
            .await
    }

    /// Get a specific API key
    pub async fn get(
        &self,
        api_key_id: &str,
        workspace_id: Option<&str>,
        options: Option<RequestOptions>,
    ) -> Result<ApiKey> {
        let _ = workspace_id;
        let path = route("/organizations/api_keys/{}", &[api_key_id])?;

        self.resource.request(HttpMethod::Get, &path, options).await
    }

    /// Create a new API key.
    ///
    /// The current Admin API does not support API-key creation programmatically.
    pub async fn create(
        &self,
        _request: ApiKeyCreateRequest,
        workspace_id: Option<&str>,
        options: Option<RequestOptions>,
    ) -> Result<ApiKey> {
        let _ = workspace_id;
        let _ = options;
        Err(AnthropicError::invalid_input(
            "Creating Admin API keys via API is not supported by the current Anthropic Admin API",
        ))
    }

    /// Update an API key
    pub async fn update(
        &self,
        api_key_id: &str,
        request: ApiKeyUpdateRequest,
        workspace_id: Option<&str>,
        options: Option<RequestOptions>,
    ) -> Result<ApiKey> {
        let _ = workspace_id;
        let path = route("/organizations/api_keys/{}", &[api_key_id])?;

        self.resource
            .send(HttpMethod::Post, &path, &request, options)
            .await
    }

    /// Rotate an API key.
    ///
    /// Not currently supported by the public Admin API.
    pub async fn rotate(
        &self,
        api_key_id: &str,
        workspace_id: Option<&str>,
        options: Option<RequestOptions>,
    ) -> Result<ApiKey> {
        let _ = api_key_id;
        let _ = workspace_id;
        let _ = options;
        Err(AnthropicError::invalid_input(
            "Rotating Admin API keys via API is not supported by the current Anthropic Admin API",
        ))
    }

    /// Delete an API key.
    ///
    /// Not currently supported by the public Admin API.
    pub async fn delete(
        &self,
        api_key_id: &str,
        workspace_id: Option<&str>,
        options: Option<RequestOptions>,
    ) -> Result<()> {
        let _ = api_key_id;
        let _ = workspace_id;
        let _ = options;
        Err(AnthropicError::invalid_input(
            "Deleting Admin API keys via API is not supported by the current Anthropic Admin API",
        ))
    }

    /// List all API keys (convenience method)
    pub async fn list_all(
        &self,
        workspace_id: Option<&str>,
        options: Option<RequestOptions>,
    ) -> Result<Vec<ApiKey>> {
        let mut all_keys = Vec::new();
        let mut after_id: Option<String> = None;

        loop {
            let mut params = ApiKeyListParams::new().with_limit(100);
            if let Some(workspace_id) = workspace_id {
                params = params.with_workspace_id(workspace_id);
            }
            if let Some(after_id_value) = &after_id {
                params = params.with_after_id(after_id_value.clone());
            }

            let response = self.list_with_params(params, options.clone()).await?;

            all_keys.extend(response.data);

            match id_cursor(response.has_more, response.last_id)? {
                Some(cursor) => after_id = Some(cursor),
                None => break,
            }
        }

        Ok(all_keys)
    }

    /// List API keys by status
    pub async fn list_by_status(
        &self,
        status: &str,
        workspace_id: Option<&str>,
        options: Option<RequestOptions>,
    ) -> Result<Vec<ApiKey>> {
        let all_keys = self.list_all(workspace_id, options).await?;

        Ok(all_keys
            .into_iter()
            .filter(|key| key.status.as_deref() == Some(status))
            .collect())
    }
}
