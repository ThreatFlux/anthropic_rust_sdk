//! Connectors, and requests for them.

use crate::api::resource::page_params;
use crate::models::macros::{open_string_enum, open_tagged_enum, request_struct, response_struct};
use jiff::Timestamp;

response_struct! {
    /// A connector in Anthropic's directory.
    pub struct DirectoryConnector {
        required {
            /// ID
            id: String,
        }
        optional {
            /// Description
            description: String,
            /// Page of the connector in the directory
            directory_url: String,
            /// Name
            name: String,
            /// Origin of the server's URL, without path or query
            url: String,
        }
    }
}

response_struct! {
    /// A connector that members can no longer ask for.
    pub struct ConnectorRequestBlock {
        required {
            /// When it was created
            created_at: Timestamp,
            /// The connector in the directory
            directory_connector: DirectoryConnector,
        }
    }
}

response_struct! {
    /// Confirms that a connector request block was deleted.
    pub struct DeletedConnectorRequestBlock {
        required {
            /// ID of the connector in the directory
            directory_connector_id: String,
        }
    }
}

open_tagged_enum! {
    /// Who did something with a connector.
    #[derive(Debug, Clone, PartialEq)]
    pub enum ConnectorActor {
        /// A person
        #[serde(rename = "user_actor")]
        UserActor {
            /// Email address. `None` once the person has left the organization or deleted the
            /// account
            #[serde(default, skip_serializing_if = "Option::is_none")]
            email_address: Option<String>,
            /// Name
            #[serde(default, skip_serializing_if = "Option::is_none")]
            name: Option<String>,
            /// ID of the user
            user_id: String,
        },
        /// An API key
        #[serde(rename = "api_actor")]
        ApiActor {
            /// ID of the API key
            api_key_id: String,
        },
    }
}

open_string_enum! {
    /// Status of a request for a connector.
    pub enum ConnectorRequestStatus {
        /// Approved
        Approved = "approved",
        /// Denied
        Denied = "denied",
        /// Not finished yet
        Pending = "pending",
    }
}

response_struct! {
    /// What members asked for, one entry for each connector.
    pub struct ConnectorRequest {
        required {
            /// Whether members can no longer ask for it
            blocked: bool,
            /// When it was created
            created_at: Timestamp,
            /// The connector in the directory
            directory_connector: DirectoryConnector,
            /// When a member last asked for it
            latest_requested_at: Timestamp,
            /// Status
            status: ConnectorRequestStatus,
        }
        optional {
            /// ID of the connector
            connector_id: String,
            /// ID of the decision
            resolution_id: String,
            /// When it was decided
            resolved_at: Timestamp,
            /// Who decided
            resolved_by: ConnectorActor,
        }
    }
}

response_struct! {
    /// A member who asked for a connector.
    pub struct ConnectorRequestRequester {
        required {
            /// The member who asked
            actor: ConnectorActor,
            /// When it was created
            created_at: Timestamp,
            /// ID of the connector in the directory
            directory_connector_id: String,
            /// Status
            status: ConnectorRequestStatus,
        }
        optional {
            /// ID of the decision
            resolution_id: String,
            /// When it was decided
            resolved_at: Timestamp,
            /// Who decided
            resolved_by: ConnectorActor,
        }
    }
}

open_tagged_enum! {
    /// Who added a connector.
    #[derive(Debug, Clone, PartialEq)]
    pub enum ConnectorCreator {
        /// A person
        #[serde(rename = "user_actor")]
        UserActor {
            /// Email address. `None` without a verified one
            #[serde(default, skip_serializing_if = "Option::is_none")]
            email_address: Option<String>,
            /// Name
            #[serde(default, skip_serializing_if = "Option::is_none")]
            name: Option<String>,
            /// ID of the user
            user_id: String,
        },
        /// An API key
        #[serde(rename = "api_actor")]
        ApiActor {
            /// ID of the API key
            api_key_id: String,
        },
        /// Anthropic
        #[serde(rename = "system_actor")]
        SystemActor {
            /// Which of Anthropic's processes did it
            #[serde(default, skip_serializing_if = "Option::is_none")]
            service: Option<String>,
        },
    }
}

open_string_enum! {
    /// Whether a connector comes from the directory.
    pub enum ConnectorInstallationSource {
        /// One of your own
        Custom = "custom",
        /// `directory`
        Directory = "directory",
    }
}

open_string_enum! {
    /// The most that a member can allow.
    pub enum ConnectorToolPermission {
        /// Allow it
        Allow = "allow",
        /// Ask first
        Ask = "ask",
        /// `blocked`
        Blocked = "blocked",
    }
}

response_struct! {
    /// The most that a member can allow for a tool.
    pub struct ConnectorToolPolicy {
        required {
            /// The most that a member can allow
            max_permission: ConnectorToolPermission,
            /// Name of the tool, or `*` for all others
            tool_name: String,
        }
    }
}

response_struct! {
    /// A connector of the organization.
    pub struct Connector {
        required {
            /// ID
            id: String,
            /// When it was created
            created_at: Timestamp,
            /// Whether it is switched on
            enabled: bool,
            /// Whether it comes from the directory
            installation_source: ConnectorInstallationSource,
            /// Whether the organization's identity provider signs members in
            managed_auth: bool,
            /// What members can allow for each tool
            tool_policies: Vec<ConnectorToolPolicy>,
            /// When it was last changed
            updated_at: Timestamp,
        }
        optional {
            /// Who created it
            created_by: ConnectorCreator,
            /// The connector in the directory
            directory_connector: DirectoryConnector,
            /// Name
            name: String,
            /// Who changed it last
            updated_by: ConnectorActor,
            /// Origin of the server's URL, without path or query
            url: String,
        }
    }
}

open_string_enum! {
    /// Which grant of a role applies to a connector.
    pub enum ConnectorRbacRoleGrant {
        /// Every connector
        AllConnectors = "all_connectors",
        /// A connector
        Connector = "connector",
    }
}

open_string_enum! {
    /// What a role allows for a connector.
    pub enum ConnectorRbacRolePermission {
        /// Allow it
        Allow = "allow",
        /// Ask first
        Ask = "ask",
        /// `blocked`
        Blocked = "blocked",
        /// One of your own
        Custom = "custom",
    }
}

response_struct! {
    /// What a role may do with a connector.
    pub struct ConnectorRbacRole {
        required {
            /// ID of the connector
            connector_id: String,
            /// What the role allows
            permission: ConnectorRbacRolePermission,
            /// ID of the RBAC role
            rbac_role_id: String,
        }
        optional {
            /// Which grant of the role applies
            granted_via: ConnectorRbacRoleGrant,
        }
    }
}

request_struct! {
    /// Which child organization to look in.
    pub struct ConnectorRequestBlockGetParams {
        optional {
            /// ID of the child organization, for a parent organization
            organization_id: String,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of connector request blocks.
    pub struct ConnectorRequestBlockListParams {
        optional {
            /// Page size
            limit: u32,
            /// ID of the child organization, for a parent organization
            organization_id: String,
            /// Token from the previous page's `next_page`
            page: String,
        }
    }
}

request_struct! {
    /// Which child organization to look in.
    pub struct ConnectorRequestGetParams {
        optional {
            /// ID of the child organization, for a parent organization
            organization_id: String,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of connector requests.
    pub struct ConnectorRequestListParams {
        optional {
            /// Only these actors
            actor_ids: Vec<String>,
            /// Only these directory connectors
            directory_connector_ids: Vec<String>,
            /// Page size
            limit: u32,
            /// ID of the child organization, for a parent organization
            organization_id: String,
            /// Token from the previous page's `next_page`
            page: String,
            /// Only these statuses
            status: Vec<ConnectorRequestStatus>,
        }
    }
}

request_struct! {
    /// How to deny a request.
    pub struct ConnectorRequestDenyRequest {
        optional {
            /// Whether to also block further requests
            block: bool,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of connector requesters.
    pub struct ConnectorRequesterListParams {
        optional {
            /// Only these actors
            actor_ids: Vec<String>,
            /// Page size
            limit: u32,
            /// ID of the child organization, for a parent organization
            organization_id: String,
            /// Token from the previous page's `next_page`
            page: String,
            /// Only these resolutions
            resolution_ids: Vec<String>,
            /// Only these statuses
            status: Vec<ConnectorRequestStatus>,
        }
    }
}

request_struct! {
    /// Which child organization to look in.
    pub struct ConnectorGetParams {
        optional {
            /// ID of the child organization, for a parent organization
            organization_id: String,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of connectors.
    pub struct ConnectorListParams {
        optional {
            /// Created after this time
            #[serde(rename = "created_at[gt]")]
            created_at_gt: Timestamp,
            /// Created at or after this time
            #[serde(rename = "created_at[gte]")]
            created_at_gte: Timestamp,
            /// Created before this time
            #[serde(rename = "created_at[lt]")]
            created_at_lt: Timestamp,
            /// Created at or before this time
            #[serde(rename = "created_at[lte]")]
            created_at_lte: Timestamp,
            /// Only these directory connectors
            directory_connector_ids: Vec<String>,
            /// Only connectors that are switched on, or only those that are off
            enabled: bool,
            /// Only those from the directory, or only others
            installation_source: ConnectorInstallationSource,
            /// Page size
            limit: u32,
            /// ID of the child organization, for a parent organization
            organization_id: String,
            /// Token from the previous page's `next_page`
            page: String,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of connector RBAC roles.
    pub struct ConnectorRbacRoleListParams {
        optional {
            /// Page size
            limit: u32,
            /// ID of the child organization, for a parent organization
            organization_id: String,
            /// Token from the previous page's `next_page`
            page: String,
        }
    }
}

page_params!(ConnectorListParams, ConnectorRbacRoleListParams, ConnectorRequestBlockListParams, ConnectorRequestListParams, ConnectorRequesterListParams; optional ConnectorListParams, ConnectorRbacRoleListParams, ConnectorRequestBlockListParams, ConnectorRequestListParams, ConnectorRequesterListParams);
