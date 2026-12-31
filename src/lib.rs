//! # Anthropic Rust SDK
//!
//! An async, typed client for the Anthropic API. This is an unofficial,
//! community-maintained SDK and is not developed, endorsed, or supported by
//! Anthropic.
//!
//! The crate provides high-level clients for Messages, Models, Message Batches,
//! Files, Skills, Managed Agents, administration and analytics, and selected beta
//! or research-preview resources. API schemas and preview availability can change
//! independently of a crate release; consult the repository's coverage notes
//! and Anthropic's official API documentation before relying on a less common
//! surface.
//!
//! ## Operational behavior
//!
//! - Non-streaming requests retry timeouts, failures to connect or send, HTTP 408,
//!   409 and 429, and every 5xx response by default. An `x-should-retry` header
//!   overrules that, and the waits add up to 5 minutes at most. Multipart uploads
//!   and file downloads are sent once. Use [`RequestOptions::no_retry`] when a
//!   mutation must not be replayed automatically.
//! - Streaming requests are not automatically reconnected, resumed, or retried.
//! - Request timeouts apply per attempt; total retry time can be longer. On a
//!   stream the configured timeout is the longest wait between reads.
//! - Rate-limiter utilities are available in [`utils::rate_limit`], but
//!   [`Client`] does not automatically apply them in the current implementation.
//! - A custom base URL receives the configured credential and must be trusted.
//!   Redirects to another host, port or scheme are not followed, so that no other
//!   server gets it.
//!
//! ## Quick Start
//!
//! ```rust,no_run
//! use threatflux_anthropic_sdk::{Client, MessageBuilder, DEFAULT_MODEL};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let client = Client::from_env()?;
//!     let model = std::env::var("ANTHROPIC_MODEL")
//!         .unwrap_or_else(|_| DEFAULT_MODEL.to_owned());
//!
//!     let request = MessageBuilder::new()
//!         .model(model)
//!         .max_tokens(256)
//!         .user("Explain Rust ownership in one short paragraph.")
//!         .build_validated()?;
//!
//!     let response = client.messages().create(request, None).await?;
//!     println!("{}", response.text());
//!
//!     Ok(())
//! }
//! ```
//!
//! ## Configuration
//!
//! ```rust,no_run
//! use std::time::Duration;
//! use threatflux_anthropic_sdk::{Client, Config, Result};
//!
//! fn configured_client(api_key: &str) -> Result<Client> {
//!     let config = Config::new(api_key)?
//!         .with_timeout(Duration::from_secs(30))
//!         .with_max_retries(2);
//!     Client::try_new(config)
//! }
//! ```

pub mod api;
pub mod builders;
pub mod client;
pub mod config;
pub mod error;
pub mod models;
pub mod oauth;
pub mod streaming;
pub mod tool_runner;
pub mod types;
pub mod utils;

// Re-export main types for convenience
pub use client::Client;
pub use config::{ApiVersion, Config, DEFAULT_MODEL};
pub use error::{AnthropicError, Result};
pub use oauth::{OAuthAdminClient, OAuthConfig, OAuthPrincipal, OAuthToken, TokenProvider};

// Re-export commonly used model types
#[allow(deprecated)]
pub use models::DEFAULT_COMPLETION_MODEL;
pub use models::{
    // Managed Agents types
    Agent,
    AgentCreateRequest,
    AgentListResponse,
    AgentModel,
    AgentTool,
    AgentUpdateRequest,
    ApiKey,
    ApiKeyActor,
    ApiKeyListParams,
    BatchResult,
    BillTo,
    BillingPolicy,
    // Prompt caching
    CacheControl,
    ClaudeCodeCoreMetrics,
    ClaudeCodeToolMetric,
    ClaudeCodeUsageActor,
    ClaudeCodeUsageReportParams,
    ClaudeCodeUsageReportResponse,
    ClaudeCodeUsageReportRow,
    ClearAt,
    CompactionConfig,
    CompletionRequest,
    CompletionResponse,
    CompletionStopReason,
    // Common types
    ContentBlock,
    ContentBlockDelta,
    Credential,
    CredentialCreateRequest,
    CredentialListResponse,
    Deployment,
    DeploymentCreateRequest,
    DeploymentListResponse,
    DeploymentRun,
    Dream,
    DreamCreateRequest,
    DreamError,
    DreamInput,
    DreamListParams,
    DreamListResponse,
    DreamModel,
    DreamModelConfig,
    DreamOutput,
    DreamOutputBehavior,
    DreamStatus,
    DreamUsage,
    EnrollmentUrl,
    Environment,
    EnvironmentConfig,
    EnvironmentCreateRequest,
    EnvironmentListResponse,
    // Refusal fallbacks
    Fallback,
    FallbackCreditToken,
    Fallbacks,
    // File types
    File,
    FileDownload,
    FileListResponse,
    FilePurpose,
    FileScope,
    FileStatus,
    FileUploadRequest,
    FileUploadResponse,
    ImageSource,
    Invite,
    InviteCreateRequest,
    InviteCreateRole,
    InviteDeleteResponse,
    InviteListParams,
    InviteListResponse,
    InviteStatus,
    Member,
    MemberRole,
    MemberStatus,
    MemoryStore,
    MemoryStoreCreateRequest,
    MemoryStoreListResponse,
    // Message types
    Message,
    // Batch types
    MessageBatch,
    MessageBatchCreateRequest,
    MessageBatchListResponse,
    MessageBatchRequest,
    MessageBatchResult,
    MessageBatchResultEntry,
    MessageBatchStatus,
    MessageCostReportBucket,
    MessageCostReportParams,
    MessageCostReportResponse,
    MessageDelta,
    MessageRequest,
    MessageResponse,
    MessageUsageReportBucket,
    MessageUsageReportParams,
    MessageUsageReportResponse,
    // Model types
    Model,
    ModelFamily,
    ModelLifecycle,
    ModelListResponse,
    ModelSize,
    // Admin types
    Organization,
    OutputConfig,
    OutputEffort,
    OutputFormat,
    OutputTokensDetails,
    Resumption,
    ResumptionState,
    Role,
    SendEvent,
    Session,
    SessionCreateRequest,
    SessionEvent,
    SessionEventListResponse,
    SessionListResponse,
    SessionStatus,
    SessionStopReason,
    // Skills types
    Skill,
    SkillCreateRequest,
    SkillDeleteResponse,
    SkillFileUpload,
    SkillLatestVersion,
    SkillListParams,
    SkillListResponse,
    SkillVersion,
    SkillVersionCreateRequest,
    SkillVersionDeleteResponse,
    SkillVersionListParams,
    SkillVersionListResponse,
    StopDetails,
    StopReason,
    StreamEvent,
    SystemBlock,
    SystemPrompt,
    TaskBudget,
    ThinkingConfig,
    ThreadConfig,
    TokenCountRequest,
    TokenCountResponse,
    Tool,
    ToolChoice,
    ToolResultStatus,
    Tunnel,
    TunnelCertificate,
    TunnelCertificateCreateRequest,
    TunnelCertificateListResponse,
    TunnelCreateRequest,
    TunnelListParams,
    TunnelListResponse,
    TunnelRotateTokenRequest,
    TunnelToken,
    Usage,
    UsageReport,
    User,
    UserDeleteResponse,
    UserListParams,
    UserListResponse,
    UserProfile,
    UserProfileCreateRequest,
    UserProfileListParams,
    UserProfileListResponse,
    UserProfileUpdateRequest,
    UserRole,
    UserUpdateRequest,
    UserUpdateRole,
    Vault,
    VaultCreateRequest,
    VaultListResponse,
    WebhookEvent,
    WebhookEventData,
    Workspace,
    WorkspaceDataResidency,
    WorkspaceListParams,
    WorkspaceMember,
    WorkspaceMemberCreateRequest,
    WorkspaceMemberCreateRole,
    WorkspaceMemberDeleteResponse,
    WorkspaceMemberListParams,
    WorkspaceMemberListResponse,
    WorkspaceMemberRole,
    WorkspaceMemberUpdateRequest,
    WorkspaceStatus,
};

pub use api::message_batches::{BatchResultsStream, BatchResultsStreamOptions};
pub use models::common::{RawContentBlock, ReplayUnknownPolicy};
pub use models::message::{FieldUpdate, PromptOptions, UsageDelta};
pub use models::model::ModelCapabilities;
pub use models::skill::{
    CurrentSkill, CurrentSkillCreateRequest, CurrentSkillListResponse, CurrentSkillVersion,
    CurrentSkillVersionCreateRequest, CurrentSkillVersionListResponse,
};
pub use streaming::StreamLimits;
pub use types::{PageStream, PaginationLimits};

// Re-export utility types
pub use types::{
    ApiErrorResponse, HttpMethod, ModelCapability, PaginatedResponse, Pagination, RequestOptions,
    RequestPriority, TokenPage,
};

// Re-export streaming types
pub use streaming::{EventParser, MessageStream, SessionEventStream};

// Re-export builders
pub use builders::{batch_builder::BatchBuilder, message_builder::MessageBuilder};

// API version constant
pub const API_VERSION: &str = "2023-06-01";

/// Calendar date used by Claude Code usage reports.
pub use jiff::civil::Date;
/// Maintained UTC instant used by public SDK models.
pub use jiff::Timestamp;
