//! Memory stores, memories and their history.

use crate::api::resource::page_params;
use crate::models::macros::{open_string_enum, open_tagged_enum, request_struct, response_struct};
use crate::types::TokenPage;
use jiff::Timestamp;
use std::collections::HashMap;

response_struct! {
    /// A text file in a memory store.
    pub struct Memory {
        required {
            /// ID
            id: String,
            /// SHA-256 of the content, in lowercase hex
            content_sha256: String,
            /// Size of the content in bytes
            content_size_bytes: i64,
            /// When it was created
            created_at: Timestamp,
            /// ID of the memory store
            memory_store_id: String,
            /// ID of the version that holds the current content
            memory_version_id: String,
            /// Path in the store, starting with `/`
            path: String,
            /// When it was last changed
            updated_at: Timestamp,
        }
        optional {
            /// Text of the memory. `None` in the basic view
            content: String,
        }
    }
}

open_tagged_enum! {
    /// An entry in a listing of a memory store.
    #[derive(Debug, Clone, PartialEq)]
    pub enum MemoryListItem {
        /// A memory
        #[serde(rename = "memory")]
        Memory(Memory),
        /// Memories below a common path
        #[serde(rename = "memory_prefix")]
        MemoryPrefix {
            /// Path prefix of the memories, ending in `/`. Pass it as `path_prefix` to list
            /// them
            path: String,
        },
    }
}

response_struct! {
    /// Confirms that a memory was deleted.
    pub struct DeletedMemory {
        required {
            /// ID
            id: String,
        }
    }
}

response_struct! {
    /// Text files that an agent keeps between sessions.
    pub struct MemoryStore {
        required {
            /// ID
            id: String,
            /// When it was created
            created_at: Timestamp,
            /// Description
            description: String,
            /// Your own key-value pairs
            metadata: HashMap<String, String>,
            /// Name
            name: String,
            /// When it was last changed
            updated_at: Timestamp,
        }
        optional {
            /// When it was archived, or `None`
            archived_at: Timestamp,
        }
    }
}

response_struct! {
    /// Confirms that a memory store was deleted.
    pub struct DeletedMemoryStore {
        required {
            /// ID
            id: String,
        }
    }
}

open_string_enum! {
    /// What happened to a memory.
    pub enum MemoryVersionOperation {
        /// Created
        Created = "created",
        /// Changed
        Modified = "modified",
        /// Deleted
        Deleted = "deleted",
    }
}

open_tagged_enum! {
    /// Who changed a memory.
    #[derive(Debug, Clone, PartialEq)]
    pub enum MemoryActor {
        /// An agent in a session
        #[serde(rename = "session_actor")]
        SessionActor {
            /// ID of the session
            session_id: String,
        },
        /// A request with an API key
        #[serde(rename = "api_actor")]
        ApiActor {
            /// ID of the API key
            api_key_id: String,
        },
        /// A person
        #[serde(rename = "user_actor")]
        UserActor {
            /// ID of the user
            user_id: String,
        },
        /// A service account
        #[serde(rename = "service_account_actor")]
        ServiceAccountActor {
            /// ID of the service account
            service_account_id: String,
        },
    }
}

response_struct! {
    /// One change to a memory.
    pub struct MemoryVersion {
        required {
            /// ID
            id: String,
            /// When it was created
            created_at: Timestamp,
            /// ID of the memory
            memory_id: String,
            /// ID of the memory store
            memory_store_id: String,
            /// What happened to the memory
            operation: MemoryVersionOperation,
        }
        optional {
            /// Text of this version. `None` in the basic view, for a deletion and once redacted
            content: String,
            /// SHA-256 of the content, in lowercase hex
            content_sha256: String,
            /// Size of the content in bytes
            content_size_bytes: i64,
            /// Who made the change
            created_by: MemoryActor,
            /// Path in the store, starting with `/`
            path: String,
            /// When the content was redacted, or `None`
            redacted_at: Timestamp,
            /// Who redacted the content
            redacted_by: MemoryActor,
        }
    }
}

open_string_enum! {
    /// How much of a memory to return.
    pub enum MemoryView {
        /// Without the content
        Basic = "basic",
        /// With the content
        Full = "full",
    }
}

request_struct! {
    /// What must still hold for a change to be made.
    pub struct MemoryPrecondition {
        type "content_sha256";
        optional {
            /// SHA-256 that the memory's current content must have, in lowercase hex
            content_sha256: String,
        }
    }
}

request_struct! {
    /// Settings for a new memory.
    pub struct MemoryCreateRequest {
        required {
            /// Path in the store, starting with `/`
            path: String,
            /// Text of the memory
            content: String,
        }
    }
}

request_struct! {
    /// What to return for a new memory.
    pub struct MemoryCreateParams {
        optional {
            /// Whether the reply includes the content
            view: MemoryView,
        }
    }
}

request_struct! {
    /// How much of a memory to return.
    pub struct MemoryGetParams {
        optional {
            /// Whether the reply includes the content
            view: MemoryView,
        }
    }
}

request_struct! {
    /// Changes to a memory. Fields left out keep their value.
    pub struct MemoryUpdateRequest {
        optional {
            /// Change the memory only if this still holds
            precondition: MemoryPrecondition,
        }
        clearable {
            /// New text of the memory
            content: String,
            /// New path, starting with `/`, which renames the memory
            path: String,
        }
    }
}

request_struct! {
    /// What to return for a changed memory.
    pub struct MemoryUpdateParams {
        optional {
            /// Whether the reply includes the content
            view: MemoryView,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of memories.
    pub struct MemoryListParams {
        optional {
            /// How far below the path prefix to list. 0 lists everything below it, and 1 groups
            /// deeper memories
            depth: i64,
            /// Page size
            limit: u32,
            /// Token from the previous page's `next_page`
            page: String,
            /// Only memories whose path starts with this
            path_prefix: String,
            /// Whether the reply includes the content
            view: MemoryView,
        }
    }
}

request_struct! {
    /// What must still hold for a memory to be deleted.
    pub struct MemoryDeleteParams {
        optional {
            /// Delete the memory only if its content still has this hash
            expected_content_sha256: String,
        }
    }
}

request_struct! {
    /// Settings for a new memory store.
    pub struct MemoryStoreCreateRequest {
        required {
            /// Name
            name: String,
        }
        optional {
            /// Description
            description: String,
            /// Your own key-value pairs
            metadata: HashMap<String, String>,
        }
    }
}

request_struct! {
    /// Changes to a memory store. Fields left out keep their value.
    pub struct MemoryStoreUpdateRequest {
        clearable {
            /// Description
            description: String,
            /// Your own key-value pairs
            metadata: HashMap<String, Option<String>>,
            /// Name
            name: String,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of memory stores.
    pub struct MemoryStoreListParams {
        optional {
            /// Created at or after this time
            #[serde(rename = "created_at[gte]")]
            created_at_gte: Timestamp,
            /// Created at or before this time
            #[serde(rename = "created_at[lte]")]
            created_at_lte: Timestamp,
            /// Whether to include archived ones
            include_archived: bool,
            /// Page size
            limit: u32,
            /// Token from the previous page's `next_page`
            page: String,
        }
    }
}

request_struct! {
    /// How much of a memory version to return.
    pub struct MemoryVersionGetParams {
        optional {
            /// Whether the reply includes the content
            view: MemoryView,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of memory versions.
    pub struct MemoryVersionListParams {
        optional {
            /// ID of the API key
            api_key_id: String,
            /// Created at or after this time
            #[serde(rename = "created_at[gte]")]
            created_at_gte: Timestamp,
            /// Created at or before this time
            #[serde(rename = "created_at[lte]")]
            created_at_lte: Timestamp,
            /// Page size
            limit: u32,
            /// ID of the memory
            memory_id: String,
            /// What happened to the memory
            operation: MemoryVersionOperation,
            /// Token from the previous page's `next_page`
            page: String,
            /// ID of the service account
            service_account_id: String,
            /// ID of the session
            session_id: String,
            /// Whether the reply includes the content
            view: MemoryView,
        }
    }
}

/// A page of memory stores.
pub type MemoryStoreListResponse = TokenPage<MemoryStore>;

/// A page of memories.
pub type MemoryListResponse = TokenPage<MemoryListItem>;

/// A page of memory versions.
pub type MemoryVersionListResponse = TokenPage<MemoryVersion>;

page_params!(MemoryListParams, MemoryStoreListParams, MemoryVersionListParams; optional MemoryListParams, MemoryStoreListParams, MemoryVersionListParams);
