//! Models of Claude Managed Agents (beta).
//!
//! Enums read values and kinds that the SDK does not know into `Unknown`, and
//! structs keep unknown fields in `extra`, so that a newer API does not break
//! reading.

pub mod agent;
pub mod deployment;
pub mod environment;
pub mod memory;
pub mod session;
pub mod session_event;
pub mod vault;

pub use agent::{
    Agent, AgentCreateRequest, AgentEffort, AgentGetParams, AgentListParams, AgentListResponse,
    AgentModel, AgentReference, AgentSkill, AgentSpeed, AgentTool, AgentToolConfig,
    AgentToolDefaults, AgentToolName, AgentUpdateRequest, AgentVersionListParams, CustomTool,
    CustomToolInputSchema, ExecutionIdentity, McpServer, McpToolConfig, McpToolDefaults,
    Multiagent, MultiagentAdvisor, MultiagentCoordinatorAgent, MultiagentInlineAgents,
    MultiagentParams, MultiagentPredefinedAgent, MultiagentRosterEntry, MultiagentSubagents,
    MultiagentSubagentsParams, MultiagentWorkflows, MultiagentWorkflowsParams, PermissionPolicy,
    UserLocation, WebFetchUrlSourceToolFilter, WebFetchUrlSourceToolReference,
    WebFetchUrlSourceUserInput, WebFetchUrlSources,
};
pub use deployment::{
    Deployment, DeploymentCreateRequest, DeploymentListParams, DeploymentListResponse,
    DeploymentPausedError, DeploymentPausedReason, DeploymentResource, DeploymentRun,
    DeploymentRunError, DeploymentRunErrorKind, DeploymentRunListParams, DeploymentRunListResponse,
    DeploymentSchedule, DeploymentStatus, DeploymentTrigger, DeploymentTriggerType,
    DeploymentUpdateRequest,
};
pub use environment::{
    DeletedEnvironment, Environment, EnvironmentConfig, EnvironmentCreateRequest,
    EnvironmentListParams, EnvironmentListResponse, EnvironmentPackages, EnvironmentScope,
    EnvironmentUpdateRequest, EnvironmentWork, EnvironmentWorkHeartbeat,
    EnvironmentWorkHeartbeatParams, EnvironmentWorkListParams, EnvironmentWorkPollParams,
    EnvironmentWorkQueueStats, EnvironmentWorkSession, EnvironmentWorkState,
    EnvironmentWorkStopRequest, EnvironmentWorkUpdateRequest, NetworkingConfig,
};
pub use memory::{
    DeletedMemory, DeletedMemoryStore, Memory, MemoryActor, MemoryCreateParams,
    MemoryCreateRequest, MemoryDeleteParams, MemoryGetParams, MemoryListItem, MemoryListParams,
    MemoryListResponse, MemoryPrecondition, MemoryStore, MemoryStoreCreateRequest,
    MemoryStoreListParams, MemoryStoreListResponse, MemoryStoreUpdateRequest, MemoryUpdateParams,
    MemoryUpdateRequest, MemoryVersion, MemoryVersionGetParams, MemoryVersionListParams,
    MemoryVersionListResponse, MemoryVersionOperation, MemoryView,
};
pub use session::{
    AgentWithOverrides, BudgetLimit, Currency, DeletedSession, DeletedSessionResource,
    EventDeltaType, FileResource, GithubRepositoryResource, GithubRepositoryResourceParams,
    InlineAgent, MemoryStoreAccess, MemoryStoreResource, MonetaryAmount, OutcomeEvaluation,
    OutcomeRubric, RepositoryCheckout, SendEvent, Session, SessionAgent, SessionAgentRef,
    SessionAgentUpdate, SessionAsyncTools, SessionCacheCreationUsage, SessionCreateRequest,
    SessionListParams, SessionListResponse, SessionMultiagent, SessionMultiagentCoordinatorAgent,
    SessionMultiagentSubagents, SessionMultiagentWorkflows, SessionResource,
    SessionResourceListParams, SessionResourceListResponse, SessionResourceParams,
    SessionResourceUpdateRequest, SessionServerToolUsage, SessionStats, SessionStatus,
    SessionStatuses, SessionThread, SessionThreadAgent, SessionThreadEventListParams,
    SessionThreadListParams, SessionThreadListResponse, SessionThreadStats, SessionThreadStatus,
    SessionThreadUsage, SessionUpdateRequest, SessionUsage, SortOrder, ThreadAgent,
    ToolConfirmation,
};
pub use session_event::{
    AgentAutoEvaluatedPermission, AgentEvaluatedPermission, AgentToolEvaluation, DeltaContent,
    RetryStatus, SendSessionEvents, SessionError, SessionErrorKind, SessionEvent,
    SessionEventListParams, SessionEventListResponse, SessionEventSendRequest, SessionEventType,
    SessionRefusalStopDetails, SessionRefusalStopDetailsCategory, SessionStopReason,
    SessionUsageSnapshot, SpanModelUsage, StartEventPreview, WorkflowRunError,
    WorkflowRunErrorKind, WorkflowRunPhase, WorkflowRunResult,
};
pub use vault::{
    Credential, CredentialAuth, CredentialAuthParams, CredentialAuthUpdate,
    CredentialCreateRequest, CredentialHttpResponse, CredentialListParams, CredentialListResponse,
    CredentialNetworking, CredentialNetworkingParams, CredentialRefreshCheck,
    CredentialRefreshStatus, CredentialUpdateRequest, CredentialValidation,
    CredentialValidationStatus, DeletedCredential, DeletedVault, EnvironmentVariableParams,
    InjectionLocation, InjectionLocationParams, InjectionLocationUpdate, McpOAuthParams,
    McpOAuthRefresh, McpOAuthRefreshParams, McpOAuthRefreshUpdate, McpProbe,
    TokenEndpointAuthMethod, TokenEndpointAuthParams, TokenEndpointAuthUpdate, Vault,
    VaultCreateRequest, VaultListParams, VaultListResponse, VaultUpdateRequest,
};
