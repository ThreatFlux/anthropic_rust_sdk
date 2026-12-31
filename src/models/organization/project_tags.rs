//! Tags of claude.ai projects.

use crate::api::resource::page_params;
use crate::models::macros::{request_struct, response_struct};
use jiff::Timestamp;
use std::collections::HashMap;

response_struct! {
    /// A key that projects can be tagged with.
    pub struct ProjectTagKey {
        required {
            /// ID
            id: String,
            /// Whether projects can use values that are not on the list
            allow_any_value: bool,
            /// Whether chats and sessions can have the tag too
            allow_on_chats_and_sessions: bool,
            /// When it was created
            created_at: Timestamp,
            /// Name of the key
            key: String,
        }
        optional {
            /// When it was archived, or `None`
            archived_at: Timestamp,
        }
    }
}

response_struct! {
    /// A value listed for a tag key.
    pub struct ProjectTagValue {
        required {
            /// When it was created
            created_at: Timestamp,
            /// ID of the tag key
            project_tag_key_id: String,
            /// Value
            value: String,
        }
        optional {
            /// When it was archived, or `None`
            archived_at: Timestamp,
        }
    }
}

response_struct! {
    /// The tags of a project.
    pub struct ProjectTags {
        required {
            /// ID of the claude.ai project
            claude_project_id: String,
            /// Tags, by the name of the key
            tags: HashMap<String, String>,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of project tag keies.
    pub struct ProjectTagKeyListParams {
        optional {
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
    /// Settings for a new project tag value.
    pub struct ProjectTagValueCreateRequest {
        required {
            /// Value
            value: String,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of project tag values.
    pub struct ProjectTagValueListParams {
        optional {
            /// Whether to include archived ones
            include_archived: bool,
            /// Page size
            limit: u32,
            /// Token from the previous page's `next_page`
            page: String,
            /// Only values that start with this
            prefix: String,
        }
    }
}

request_struct! {
    /// Changes to a project tags. Fields left out keep their value.
    pub struct ProjectTagsUpdateRequest {
        required {
            /// Tags to change, by the name of the key. `None` removes one, and a key left out
            /// keeps its value
            tags: HashMap<String, Option<String>>,
        }
    }
}

page_params!(ProjectTagKeyListParams, ProjectTagValueListParams; optional ProjectTagKeyListParams, ProjectTagValueListParams);
