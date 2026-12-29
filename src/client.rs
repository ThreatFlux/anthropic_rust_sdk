//! HTTP client for the Anthropic API

/// Anthropic API version
pub const API_VERSION: &str = "2023-06-01";

/// Beta headers for various features.
///
/// Note: prompt caching, structured outputs, the `effort` parameter, and
/// fine-grained tool streaming are now GA and need no header.
pub mod beta_headers {
    /// Files API beta header
    pub const FILES_API: &str = "files-api-2025-04-14";
    /// PDF support beta header
    pub const PDF_SUPPORT: &str = "pdfs-2024-09-25";
    /// Prompt caching beta header (now GA; retained for older endpoints)
    pub const PROMPT_CACHING: &str = "prompt-caching-2024-07-31";
    /// Prompt tools beta header
    pub const PROMPT_TOOLS: &str = "prompt-tools-2025-04-02";
    /// 1M context window
    pub const CONTEXT_1M: &str = "context-1m-2025-08-07";
    /// Extended thinking with tools beta header
    pub const EXTENDED_THINKING_TOOLS: &str = "extended-thinking-tools-2025-05-01";
    /// Skills API beta header
    pub const SKILLS_API: &str = "skills-2025-10-02";
    /// Server-side refusal fallbacks (current beta revision).
    pub const SERVER_SIDE_FALLBACK: &str = "server-side-fallback-2026-07-01";
    /// Legacy server-side fallback beta revision.
    pub const SERVER_SIDE_FALLBACK_2026_06: &str = "server-side-fallback-2026-06-01";
    /// Fallback credit repricing for client-side retries (current revision).
    pub const FALLBACK_CREDIT: &str = "fallback-credit-2026-07-01";
    /// Legacy fallback credit beta revision.
    pub const FALLBACK_CREDIT_2026_06: &str = "fallback-credit-2026-06-01";
    /// Thinking-token usage breakdown.
    pub const THINKING_TOKEN_COUNT: &str = "thinking-token-count-2026-05-13";
    /// Agentic task budgets
    pub const TASK_BUDGETS: &str = "task-budgets-2026-03-13";
    /// Context compaction
    pub const COMPACTION: &str = "compact-2026-01-12";
    /// Mid-conversation system messages
    pub const MID_CONVERSATION_SYSTEM: &str = "mid-conversation-system-2026-04-07";
    /// MCP client connector
    pub const MCP_CLIENT: &str = "mcp-client-2025-11-20";
    /// User Profiles attribution and enrollment API
    pub const USER_PROFILES: &str = "user-profiles-2026-03-24";
    /// Dreams research-preview API
    pub const DREAMING: &str = "dreaming-2026-04-21";
    /// MCP Tunnels research-preview API
    pub const MCP_TUNNELS: &str = "mcp-tunnels-2026-06-22";
    /// Mid-conversation tool additions/removals
    pub const MID_CONVERSATION_TOOL_CHANGES: &str = "mid-conversation-tool-changes-2026-07-01";
    /// Agent memory beta capabilities
    pub const AGENT_MEMORY: &str = "agent-memory-2026-07-22";
    /// Managed agents
    pub const MANAGED_AGENTS: &str = "managed-agents-2026-04-01";
}

use crate::{
    api::{
        admin::AdminApi,
        completions::CompletionsApi,
        dreams::DreamsApi,
        files::FilesApi,
        managed_agents::{
            AgentsApi, DeploymentsApi, EnvironmentsApi, MemoryStoresApi, SessionsApi, VaultsApi,
        },
        message_batches::MessageBatchesApi,
        messages::MessagesApi,
        models::ModelsApi,
        skills::{CurrentSkillsApi, SkillsApi},
        tunnels::TunnelsApi,
        user_profiles::UserProfilesApi,
    },
    config::Config,
    error::{AnthropicError, Result},
    types::{HttpMethod, RequestOptions},
    utils::{
        http::{HttpClient, RateLimits},
        retry::RetryClient,
    },
};
use reqwest::header::{HeaderMap, HeaderValue};
use serde::de::DeserializeOwned;
use std::sync::Arc;
use url::Url;

/// Main client for the Anthropic API
#[derive(Clone)]
pub struct Client {
    config: Arc<Config>,
    http_client: HttpClient,
    retry_client: RetryClient,
}

impl Client {
    /// Helper function to create consistent config errors
    fn config_error(message: &str, error: impl std::fmt::Display) -> AnthropicError {
        AnthropicError::config(format!("{}: {}", message, error))
    }

    /// Create a new client with the given configuration, panicking on invalid config
    pub fn new(config: Config) -> Self {
        Self::try_new(config).expect("Invalid configuration")
    }

    /// Create a new client with the given configuration, returning an error on invalid config
    pub fn try_new(config: Config) -> Result<Self> {
        config.validate()?;

        let config = Arc::new(config);
        let http_client = HttpClient::new(config.clone());
        let retry_client = RetryClient::with_http_client(config.clone(), http_client.clone());

        Ok(Self {
            config,
            http_client,
            retry_client,
        })
    }

    /// Create a client from environment variables
    pub fn from_env() -> Result<Self> {
        let config = Config::from_env()?;
        Self::try_new(config)
    }

    /// Get the configuration
    pub fn config(&self) -> &Config {
        &self.config
    }

    /// Rate limits from the latest response that reported them.
    ///
    /// Clones of a client share this value.
    pub fn rate_limits(&self) -> Option<RateLimits> {
        self.http_client.rate_limits()
    }

    /// Access the Messages API
    pub fn messages(&self) -> MessagesApi {
        MessagesApi::new(self.clone())
    }

    /// Access the legacy Text Completions API.
    pub fn completions(&self) -> CompletionsApi {
        CompletionsApi::new(self.clone())
    }

    /// Access the Models API
    pub fn models(&self) -> ModelsApi {
        ModelsApi::new(self.clone())
    }

    /// Access the Message Batches API
    pub fn message_batches(&self) -> MessageBatchesApi {
        MessageBatchesApi::new(self.clone())
    }

    /// Access the Files API
    pub fn files(&self) -> FilesApi {
        FilesApi::new(self.clone())
    }

    /// Access the Skills API
    pub fn skills(&self) -> SkillsApi {
        SkillsApi::new(self.clone())
    }

    /// Access the current Skills schema without the dated legacy beta header.
    pub fn skills_current(&self) -> CurrentSkillsApi {
        CurrentSkillsApi::new(self.clone())
    }

    /// Access the legacy Skills schema using its dated beta header.
    pub fn skills_legacy(&self) -> SkillsApi {
        self.skills()
    }

    /// Access the Dreams research-preview API.
    pub fn dreams(&self) -> DreamsApi {
        DreamsApi::new(self.clone())
    }

    /// Access the MCP Tunnels research-preview API.
    pub fn tunnels(&self) -> TunnelsApi {
        TunnelsApi::new(self.clone())
    }

    /// Access the User Profiles beta API.
    pub fn user_profiles(&self) -> UserProfilesApi {
        UserProfilesApi::new(self.clone())
    }

    /// Access the Managed Agents — Agents API (beta).
    pub fn agents(&self) -> AgentsApi {
        AgentsApi::new(self.clone())
    }

    /// Access the Managed Agents — Environments API (beta).
    pub fn environments(&self) -> EnvironmentsApi {
        EnvironmentsApi::new(self.clone())
    }

    /// Access the Managed Agents — Sessions API (beta).
    pub fn sessions(&self) -> SessionsApi {
        SessionsApi::new(self.clone())
    }

    /// Access the Managed Agents — Vaults API (beta).
    pub fn vaults(&self) -> VaultsApi {
        VaultsApi::new(self.clone())
    }

    /// Access the Managed Agents — Memory Stores API (beta).
    pub fn memory_stores(&self) -> MemoryStoresApi {
        MemoryStoresApi::new(self.clone())
    }

    /// Access the Managed Agents — Deployments API (beta).
    pub fn deployments(&self) -> DeploymentsApi {
        DeploymentsApi::new(self.clone())
    }

    /// Access the Admin API (requires admin key)
    pub fn admin(&self) -> Result<AdminApi> {
        if self.config.admin_key.is_none() {
            return Err(AnthropicError::auth(
                "Admin key is required for admin operations",
            ));
        }
        Ok(AdminApi::new(self.clone()))
    }

    /// Make a raw HTTP request
    pub async fn request<T>(
        &self,
        method: HttpMethod,
        path: &str,
        body: Option<serde_json::Value>,
        options: Option<RequestOptions>,
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let url = self.build_url(path)?;
        let headers = self.build_headers(&options)?;
        let timeout = options
            .as_ref()
            .and_then(|o| o.timeout)
            .unwrap_or(self.config.timeout);

        if options.as_ref().map(|o| o.no_retry).unwrap_or(false) {
            self.http_client
                .request(method, &url, body, headers, timeout)
                .await
        } else {
            self.retry_client
                .request(method, &url, body, headers, timeout)
                .await
        }
    }

    /// Make a raw HTTP request to Admin API endpoints using admin authentication.
    pub async fn request_admin<T>(
        &self,
        method: HttpMethod,
        path: &str,
        body: Option<serde_json::Value>,
        options: Option<RequestOptions>,
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let url = self.build_url(path)?;
        let headers = self.build_admin_headers(&options)?;
        let timeout = options
            .as_ref()
            .and_then(|o| o.timeout)
            .unwrap_or(self.config.timeout);

        if options.as_ref().map(|o| o.no_retry).unwrap_or(false) {
            self.http_client
                .request(method, &url, body, headers, timeout)
                .await
        } else {
            self.retry_client
                .request(method, &url, body, headers, timeout)
                .await
        }
    }

    /// Send a multipart request with the configured transport, headers and timeout.
    ///
    /// Multipart bodies are sent once because a consumed form cannot be replayed.
    pub async fn request_multipart<T: DeserializeOwned>(
        &self,
        method: HttpMethod,
        path: &str,
        form: reqwest::multipart::Form,
        options: Option<RequestOptions>,
    ) -> Result<T> {
        let url = self.build_url(path)?;
        let mut headers = self.build_headers(&options)?;
        headers.remove(reqwest::header::CONTENT_TYPE);
        let timeout = options
            .as_ref()
            .and_then(|o| o.timeout)
            .unwrap_or(self.config.timeout);
        self.http_client
            .request_multipart(method, &url, form, headers, timeout)
            .await
    }

    /// Make a streaming request.
    ///
    /// [`Config::timeout`](crate::Config::timeout) bounds the wait for the
    /// response head and for each read of the body, not the whole stream, so a
    /// long response is not cut off while data keeps arriving. Set
    /// [`RequestOptions::timeout`] to put a deadline on the whole response.
    pub async fn request_stream(
        &self,
        method: HttpMethod,
        path: &str,
        body: Option<serde_json::Value>,
        options: Option<RequestOptions>,
    ) -> Result<reqwest::Response> {
        let url = self.build_url(path)?;
        let headers = self.build_headers(&options)?;
        let deadline = options.as_ref().and_then(|o| o.timeout);

        self.http_client
            .request_stream_with_deadline(method, &url, body, headers, deadline)
            .await
    }

    /// Build the full URL for an API endpoint
    fn build_url(&self, path: &str) -> Result<Url> {
        let path = if path.starts_with('/') {
            path
        } else {
            &format!("/{}", path)
        };
        let base = self.config.base_url.as_str().trim_end_matches('/');
        let url_str = format!("{}/v1{}", base, path);

        Url::parse(&url_str).map_err(|e| Self::config_error("Invalid URL", e))
    }

    /// Build HTTP headers for requests
    pub(crate) fn build_headers(&self, options: &Option<RequestOptions>) -> Result<HeaderMap> {
        let mut headers = HeaderMap::new();

        // Add authentication header. Anthropic API keys (sk-ant-...) require the
        // `x-api-key` header; OAuth bearer tokens use `Authorization: Bearer ...`.
        if self.config.api_key.starts_with("sk-ant-")
            && !self.config.api_key.starts_with("sk-ant-oat01-")
        {
            headers.insert(
                "x-api-key",
                HeaderValue::from_str(&self.config.api_key)
                    .map_err(|e| Self::config_error("Invalid API key header", e))?,
            );
        } else {
            let auth_value = format!("Bearer {}", self.config.api_key);
            headers.insert(
                "Authorization",
                HeaderValue::from_str(&auth_value)
                    .map_err(|e| Self::config_error("Invalid auth header", e))?,
            );
        }

        // Add API version header
        headers.insert("anthropic-version", HeaderValue::from_static(API_VERSION));

        // Add user agent
        headers.insert(
            "User-Agent",
            HeaderValue::from_str(&self.config.user_agent)
                .map_err(|e| Self::config_error("Invalid user agent", e))?,
        );

        // Add content type for JSON requests
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));

        // Add beta headers based on options
        if let Some(options) = options {
            // Collect all beta features that need to be enabled
            let mut beta_features = Vec::new();

            // Add beta headers for specific features
            if options.enable_files_api {
                beta_features.push(beta_headers::FILES_API);
            }
            if options.enable_pdf_support {
                beta_features.push(beta_headers::PDF_SUPPORT);
            }
            if options.enable_prompt_caching {
                beta_features.push(beta_headers::PROMPT_CACHING);
            }
            if options.enable_1m_context {
                beta_features.push(beta_headers::CONTEXT_1M);
            }
            if options.enable_extended_thinking_tools {
                beta_features.push(beta_headers::EXTENDED_THINKING_TOOLS);
            }
            if options.enable_skills_api {
                beta_features.push(beta_headers::SKILLS_API);
            }

            // Add custom beta features from options
            beta_features.extend(options.beta_features.iter().map(|s| s.as_str()));

            // Set the combined beta header if any features are enabled
            if !beta_features.is_empty() {
                let beta_header_value = beta_features.join(",");
                headers.insert(
                    "anthropic-beta",
                    HeaderValue::from_str(&beta_header_value)
                        .map_err(|e| Self::config_error("Invalid beta header", e))?,
                );
            }

            // Add custom headers from options
            for (key, value) in &options.headers {
                let header_name = reqwest::header::HeaderName::from_bytes(key.as_bytes())
                    .map_err(|e| Self::config_error("Invalid header name", e))?;
                headers.insert(
                    header_name,
                    HeaderValue::from_str(value)
                        .map_err(|e| Self::config_error("Invalid header value", e))?,
                );
            }
        }

        Ok(headers)
    }

    /// Build admin headers (includes admin key)
    pub(crate) fn build_admin_headers(
        &self,
        options: &Option<RequestOptions>,
    ) -> Result<HeaderMap> {
        let mut headers = self.build_headers(options)?;

        headers.remove("Authorization");

        let admin_key =
            self.config.admin_key.as_ref().ok_or_else(|| {
                AnthropicError::auth("Admin key is required for admin operations")
            })?;

        headers.insert(
            "x-api-key",
            HeaderValue::from_str(admin_key)
                .map_err(|e| Self::config_error("Invalid admin API key header", e))?,
        );

        Ok(headers)
    }
}
