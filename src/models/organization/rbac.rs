//! RBAC groups and roles.

use crate::api::resource::page_params;
use crate::models::macros::{open_string_enum, open_tagged_enum, request_struct, response_struct};
use jiff::Timestamp;

response_struct! {
    /// A user in an RBAC group.
    pub struct RbacGroupMember {
        required {
            /// When it was created
            created_at: Timestamp,
            /// Email address of the member
            email: String,
            /// ID of the RBAC group
            rbac_group_id: String,
            /// ID of the user
            user_id: String,
        }
    }
}

response_struct! {
    /// Confirms that an RBAC group member was deleted.
    pub struct DeletedRbacGroupMember {
        required {
            /// ID of the RBAC group
            rbac_group_id: String,
            /// ID of the user
            user_id: String,
        }
    }
}

open_string_enum! {
    /// Whether a group comes from an identity provider.
    pub enum RbacGroupSourceType {
        /// Created by hand
        Direct = "direct",
        /// From an identity provider
        Scim = "scim",
    }
}

response_struct! {
    /// Users who share roles.
    pub struct RbacGroup {
        required {
            /// ID
            id: String,
            /// When it was created
            created_at: Timestamp,
            /// Name
            name: String,
            /// Whether the group comes from an identity provider
            source_type: RbacGroupSourceType,
            /// When it was last changed
            updated_at: Timestamp,
        }
        optional {
            /// IDs of the group's roles. `None` when they are unavailable
            role_ids: Vec<String>,
        }
    }
}

response_struct! {
    /// Confirms that an RBAC group was deleted.
    pub struct DeletedRbacGroup {
        required {
            /// ID
            id: String,
            /// ID of the RBAC group
            rbac_group_id: String,
        }
    }
}

open_tagged_enum! {
    /// What a permission is for.
    #[derive(Debug, Clone, PartialEq)]
    pub enum RbacRolePermissionResource {
        /// The organization
        #[serde(rename = "organization")]
        Organization {
            /// ID of the organization
            organization_id: String,
        },
        /// One tool of a connector
        #[serde(rename = "connector_tool")]
        ConnectorTool {
            /// ID of the connector
            connector_id: String,
            /// Name of the tool. The API encodes a name with characters other than letters,
            /// digits, `_` and `-`
            tool_name: String,
        },
        /// One scope of a connector
        #[serde(rename = "connector_scope")]
        ConnectorScope {
            /// ID of the connector
            connector_id: String,
            /// Name of the scope. The API encodes a name with characters other than letters,
            /// digits, `_` and `-`
            scope: String,
        },
        /// A connector
        #[serde(rename = "connector")]
        Connector {
            /// ID of the connector
            connector_id: String,
        },
        /// Every connector
        #[serde(rename = "all_connectors")]
        AllConnectors,
    }
}

response_struct! {
    /// Something that a role allows.
    pub struct RbacRolePermission {
        required {
            /// What the role may do with the resource
            action: String,
            /// What the permission is for
            resource: RbacRolePermissionResource,
        }
    }
}

open_tagged_enum! {
    /// Whether a role is one of Anthropic's.
    #[derive(Debug, Clone, PartialEq)]
    pub enum RbacRoleSource {
        /// One of Anthropic's
        #[serde(rename = "built_in")]
        BuiltIn,
        /// One of your own
        #[serde(rename = "custom")]
        Custom,
    }
}

response_struct! {
    /// A set of permissions.
    pub struct RbacRole {
        required {
            /// ID
            id: String,
            /// When it was created
            created_at: Timestamp,
            /// Name shown to people
            display_name: String,
            /// Where it comes from
            source: RbacRoleSource,
            /// When it was last changed
            updated_at: Timestamp,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of RBAC group members.
    pub struct RbacGroupMemberListParams {
        optional {
            /// Page size
            limit: u32,
            /// Token from the previous page's `next_page`
            page: String,
        }
    }
}

request_struct! {
    /// A user to add to an RBAC group.
    pub struct RbacGroupMemberAddRequest {
        required {
            /// ID of the user
            user_id: String,
        }
    }
}

request_struct! {
    /// Settings for a new RBAC group.
    pub struct RbacGroupCreateRequest {
        required {
            /// Name
            name: String,
        }
    }
}

request_struct! {
    /// Changes to an RBAC group. Fields left out keep their value.
    pub struct RbacGroupUpdateRequest {
        clearable {
            /// Name
            name: String,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of RBAC groups.
    pub struct RbacGroupListParams {
        optional {
            /// Page size
            limit: u32,
            /// Token from the previous page's `next_page`
            page: String,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of RBAC role permissions.
    pub struct RbacRolePermissionListParams {
        optional {
            /// Page size
            limit: u32,
            /// Token from the previous page's `next_page`
            page: String,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of RBAC roles.
    pub struct RbacRoleListParams {
        optional {
            /// Page size
            limit: u32,
            /// Token from the previous page's `next_page`
            page: String,
        }
    }
}

page_params!(RbacGroupListParams, RbacGroupMemberListParams, RbacRoleListParams, RbacRolePermissionListParams; optional RbacGroupListParams, RbacGroupMemberListParams, RbacRoleListParams, RbacRolePermissionListParams);
