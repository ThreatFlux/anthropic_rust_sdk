//! Claude Managed Agents (beta).
//!
//! Every call adds the beta header that its endpoint needs:
//! `agent-memory-2026-07-22` for memory stores and `managed-agents-2026-04-01`
//! for the rest. The API refuses requests to memory stores that carry both.

pub mod agents;
pub mod deployments;
pub mod environments;
pub mod memory_stores;
pub mod session_events;
pub mod session_resources;
pub mod session_threads;
pub mod sessions;
pub mod vaults;

pub use agents::{AgentVersionsApi, AgentsApi};
pub use deployments::{DeploymentRunsApi, DeploymentsApi};
pub use environments::{EnvironmentWorkApi, EnvironmentsApi};
pub use memory_stores::{MemoriesApi, MemoryStoresApi, MemoryVersionsApi};
pub use session_events::SessionEventsApi;
pub use session_resources::SessionResourcesApi;
pub use session_threads::SessionThreadsApi;
pub use sessions::SessionsApi;
pub use vaults::{CredentialsApi, VaultsApi};
