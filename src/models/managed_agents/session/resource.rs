//! Files, repositories and memory stores of a session.

use crate::api::resource::page_params;
use crate::models::macros::{open_string_enum, request_struct, response_struct};
use crate::models::secret::SecretString;
use crate::types::TokenPage;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What to check out of a repository.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum RepositoryCheckout {
    /// A branch
    #[serde(rename = "branch")]
    Branch {
        /// Name
        name: String,
    },
    /// A single commit
    #[serde(rename = "commit")]
    Commit {
        /// Commit to check out, as a full SHA
        sha: String,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

response_struct! {
    /// A GitHub repository in a session's container.
    pub struct GithubRepositoryResource {
        required {
            /// ID
            id: String,
            /// When it was created
            created_at: Timestamp,
            /// Where it appears in the container
            mount_path: String,
            /// When it was last changed
            updated_at: Timestamp,
            /// URL
            url: String,
        }
        optional {
            /// Branch or commit to check out. The default branch when unset
            checkout: RepositoryCheckout,
        }
    }
}

response_struct! {
    /// A file in a session's container.
    pub struct FileResource {
        required {
            /// ID
            id: String,
            /// When it was created
            created_at: Timestamp,
            /// ID of the file
            file_id: String,
            /// Where it appears in the container
            mount_path: String,
            /// When it was last changed
            updated_at: Timestamp,
        }
    }
}

open_string_enum! {
    /// What a session may do with a memory store.
    pub enum MemoryStoreAccess {
        /// Reading and writing
        ReadWrite = "read_write",
        /// Reading only
        ReadOnly = "read_only",
    }
}

request_struct! {
    /// A memory store in a session's container.
    pub struct MemoryStoreResource {
        required {
            /// ID of the memory store
            memory_store_id: String,
        }
        optional {
            /// Whether the agent may write to the store
            access: MemoryStoreAccess,
            /// Description
            description: String,
            /// How the agent should use the store in this session
            instructions: String,
            /// Where it appears in the container
            mount_path: String,
            /// Name
            name: String,
        }
    }
}

/// A file, repository or memory store in a session's container.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum SessionResource {
    /// A GitHub repository
    #[serde(rename = "github_repository")]
    GithubRepository(GithubRepositoryResource),
    /// A file
    #[serde(rename = "file")]
    File(FileResource),
    /// A memory store
    #[serde(rename = "memory_store")]
    MemoryStore(MemoryStoreResource),
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

response_struct! {
    /// Confirms that a session resource was deleted.
    pub struct DeletedSessionResource {
        required {
            /// ID
            id: String,
            /// ID of the session resource
            session_resource_id: String,
        }
    }
}

request_struct! {
    /// A GitHub repository to clone into a session's container.
    pub struct GithubRepositoryResourceParams {
        required {
            /// URL
            url: String,
        }
        optional {
            /// GitHub token for cloning. Needed for private repositories
            authorization_token: SecretString,
            /// Branch or commit to check out. The default branch when unset
            checkout: RepositoryCheckout,
            /// Where it appears in the container
            mount_path: String,
        }
    }
}

/// A file, repository or memory store to put into a session's container.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum SessionResourceParams {
    /// A GitHub repository
    #[serde(rename = "github_repository")]
    GithubRepository(GithubRepositoryResourceParams),
    /// A file
    #[serde(rename = "file")]
    File {
        /// ID of the file
        file_id: String,
        /// Where it appears in the container
        #[serde(default, skip_serializing_if = "Option::is_none")]
        mount_path: Option<String>,
    },
    /// A memory store
    #[serde(rename = "memory_store")]
    MemoryStore(MemoryStoreResource),
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

request_struct! {
    /// A new token for a repository in a session.
    pub struct SessionResourceUpdateRequest {
        required {
            /// GitHub token for cloning. Needed for private repositories
            authorization_token: SecretString,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of session resources.
    pub struct SessionResourceListParams {
        optional {
            /// Page size
            limit: u32,
            /// Token from the previous page's `next_page`
            page: String,
        }
    }
}

/// A page of session resources.
pub type SessionResourceListResponse = TokenPage<SessionResource>;

page_params!(SessionResourceListParams; optional SessionResourceListParams);
