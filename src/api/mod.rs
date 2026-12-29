//! API modules for different Anthropic API endpoints

pub mod admin;
pub mod completions;
pub mod compliance;
pub mod dreams;
pub mod files;
pub mod managed_agents;
pub mod message_batches;
pub mod messages;
pub mod models;
pub mod organization;
pub(crate) mod resource;
pub mod skills;
pub mod tunnels;
pub mod user_profiles;
pub mod utils;

// Re-export API modules for convenience
pub use admin::AdminApi;
pub use completions::CompletionsApi;
pub use compliance::ComplianceReviewApi;
pub use dreams::DreamsApi;
pub use files::FilesApi;
pub use managed_agents::{
    AgentVersionsApi, AgentsApi, CredentialsApi, DeploymentRunsApi, DeploymentsApi,
    EnvironmentWorkApi, EnvironmentsApi, MemoriesApi, MemoryStoresApi, MemoryVersionsApi,
    SessionEventsApi, SessionResourcesApi, SessionThreadsApi, SessionsApi, VaultsApi,
};
pub use message_batches::MessageBatchesApi;
pub use messages::MessagesApi;
pub use models::ModelsApi;
pub use skills::{CurrentSkillsApi, SkillsApi};
pub use tunnels::{TunnelCertificatesApi, TunnelsApi};
pub use user_profiles::{EligibilityListsApi, GoogleDataControlsApi, UserProfilesApi};
