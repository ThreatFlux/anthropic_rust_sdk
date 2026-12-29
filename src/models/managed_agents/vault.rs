//! Vaults and the credentials in them.

use crate::api::resource::page_params;
use crate::models::macros::{open_string_enum, request_struct, response_struct};
use crate::models::message::FieldUpdate;
use crate::models::secret::SecretString;
use crate::types::TokenPage;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

/// How a token endpoint is authenticated with.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum TokenEndpointAuthMethod {
    /// None
    #[serde(rename = "none")]
    None,
    /// HTTP Basic authentication
    #[serde(rename = "client_secret_basic")]
    ClientSecretBasic,
    /// The client secret in the request body
    #[serde(rename = "client_secret_post")]
    ClientSecretPost,
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

response_struct! {
    /// How an access token is renewed.
    pub struct McpOAuthRefresh {
        required {
            /// OAuth client ID
            client_id: String,
            /// URL that issues new access tokens
            token_endpoint: String,
            /// How to authenticate with the token endpoint
            token_endpoint_auth: TokenEndpointAuthMethod,
        }
        optional {
            /// OAuth resource indicator
            resource: String,
            /// Who can see the environment
            scope: String,
        }
    }
}

response_struct! {
    /// Where in a request a secret is filled in.
    pub struct InjectionLocation {
        required {
            /// Whether the request body is searched for the placeholder
            body: bool,
            /// Whether the header values are searched for the placeholder
            header: bool,
        }
    }
}

/// Which hosts a secret may be sent to.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum CredentialNetworking {
    /// Any host
    #[serde(rename = "unrestricted")]
    Unrestricted,
    /// Only the hosts listed
    #[serde(rename = "limited")]
    Limited {
        /// Domains that the container can reach
        allowed_hosts: Vec<String>,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

/// A credential without its secrets.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum CredentialAuth {
    /// OAuth, for an MCP server
    #[serde(rename = "mcp_oauth")]
    McpOauth {
        /// URL of the MCP server that the credential is for
        mcp_server_url: String,
        /// When the access token expires
        #[serde(default, skip_serializing_if = "Option::is_none")]
        expires_at: Option<Timestamp>,
        /// How to renew the access token
        #[serde(default, skip_serializing_if = "Option::is_none")]
        refresh: Option<McpOAuthRefresh>,
    },
    /// A fixed bearer token, for an MCP server
    #[serde(rename = "static_bearer")]
    StaticBearer {
        /// URL of the MCP server that the credential is for
        mcp_server_url: String,
    },
    /// A secret behind an environment variable
    #[serde(rename = "environment_variable")]
    EnvironmentVariable {
        /// Where in a request the secret may be filled in
        injection_location: InjectionLocation,
        /// What can be reached over the network
        networking: CredentialNetworking,
        /// Name of the environment variable
        secret_name: String,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

response_struct! {
    /// A credential in a vault.
    pub struct Credential {
        required {
            /// ID
            id: String,
            /// The credential itself. Secrets are never returned
            auth: CredentialAuth,
            /// When it was created
            created_at: Timestamp,
            /// Your own key-value pairs
            metadata: HashMap<String, String>,
            /// When it was last changed
            updated_at: Timestamp,
            /// ID of the vault
            vault_id: String,
        }
        optional {
            /// When it was archived, or `None`
            archived_at: Timestamp,
            /// Name shown to people
            display_name: String,
        }
    }
}

response_struct! {
    /// Confirms that a credential was deleted.
    pub struct DeletedCredential {
        required {
            /// ID
            id: String,
            /// ID of the credential
            vault_credential_id: String,
        }
    }
}

response_struct! {
    /// The HTTP response to a failed step.
    pub struct CredentialHttpResponse {
        required {
            /// Response body, possibly shortened
            body: String,
            /// Whether `body` was shortened
            body_truncated: bool,
            /// Value of the `Content-Type` header
            content_type: String,
            /// HTTP status
            status_code: i64,
        }
    }
}

response_struct! {
    /// A failed step of a check against an MCP server.
    pub struct McpProbe {
        required {
            /// MCP method that failed
            method: String,
        }
        optional {
            /// The HTTP response behind the failure, if there was one
            http_response: CredentialHttpResponse,
        }
    }
}

open_string_enum! {
    /// How a token renewal went.
    pub enum CredentialRefreshStatus {
        /// Succeeded
        Succeeded = "succeeded",
        /// Failed
        Failed = "failed",
        /// `connect_error`
        ConnectError = "connect_error",
        /// `no_refresh_token`
        NoRefreshToken = "no_refresh_token",
    }
}

response_struct! {
    /// Result of a token renewal.
    pub struct CredentialRefreshCheck {
        required {
            /// Current status
            status: CredentialRefreshStatus,
        }
        optional {
            /// The HTTP response behind the failure, if there was one
            http_response: CredentialHttpResponse,
        }
    }
}

open_string_enum! {
    /// Result of checking a credential.
    pub enum CredentialValidationStatus {
        /// `valid`
        Valid = "valid",
        /// `invalid`
        Invalid = "invalid",
    }
}

response_struct! {
    /// Result of checking a credential against its MCP server.
    pub struct CredentialValidation {
        required {
            /// ID of the credential
            credential_id: String,
            /// Whether the credential can be renewed
            has_refresh_token: bool,
            /// Current status
            status: CredentialValidationStatus,
            /// When the check ran
            validated_at: Timestamp,
            /// ID of the vault
            vault_id: String,
        }
        optional {
            /// The step that failed, or `None`
            mcp_probe: McpProbe,
            /// How to renew the access token
            refresh: CredentialRefreshCheck,
        }
    }
}

response_struct! {
    /// A set of credentials for one of your users.
    pub struct Vault {
        required {
            /// ID
            id: String,
            /// When it was created
            created_at: Timestamp,
            /// Name shown to people
            display_name: String,
            /// Your own key-value pairs
            metadata: HashMap<String, String>,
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
    /// Confirms that a vault was deleted.
    pub struct DeletedVault {
        required {
            /// ID
            id: String,
            /// ID of the vault
            vault_id: String,
        }
    }
}

/// How to authenticate with a token endpoint.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum TokenEndpointAuthParams {
    /// None
    #[serde(rename = "none")]
    None,
    /// HTTP Basic authentication
    #[serde(rename = "client_secret_basic")]
    ClientSecretBasic {
        /// OAuth client secret
        client_secret: SecretString,
    },
    /// The client secret in the request body
    #[serde(rename = "client_secret_post")]
    ClientSecretPost {
        /// OAuth client secret
        client_secret: SecretString,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

request_struct! {
    /// How to renew an access token.
    pub struct McpOAuthRefreshParams {
        required {
            /// OAuth client ID
            client_id: String,
            /// Token used to get new access tokens
            refresh_token: SecretString,
            /// URL that issues new access tokens
            token_endpoint: String,
            /// How to authenticate with the token endpoint
            token_endpoint_auth: TokenEndpointAuthParams,
        }
        optional {
            /// OAuth resource indicator
            resource: String,
            /// Who can see the environment
            scope: String,
        }
    }
}

request_struct! {
    /// MCP OAuth, as sent in a request.
    pub struct McpOAuthParams {
        required {
            /// OAuth access token
            access_token: SecretString,
            /// URL of the MCP server that the credential is for
            mcp_server_url: String,
        }
        optional {
            /// When the access token expires
            expires_at: Timestamp,
            /// How to renew the access token
            refresh: McpOAuthRefreshParams,
        }
    }
}

/// Which hosts a secret may be sent to.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum CredentialNetworkingParams {
    /// Any host
    #[serde(rename = "unrestricted")]
    Unrestricted,
    /// Only the hosts listed
    #[serde(rename = "limited")]
    Limited {
        /// Domains that the container can reach
        allowed_hosts: Vec<String>,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

request_struct! {
    /// Where in a request to fill in a secret.
    pub struct InjectionLocationParams {
        optional {
            /// Whether the request body is searched for the placeholder
            body: bool,
            /// Whether the header values are searched for the placeholder
            header: bool,
        }
    }
}

request_struct! {
    /// Environment variable, as sent in a request.
    pub struct EnvironmentVariableParams {
        required {
            /// What can be reached over the network
            networking: CredentialNetworkingParams,
            /// Name of the environment variable
            secret_name: String,
            /// The secret to fill in. It is never returned
            secret_value: SecretString,
        }
        optional {
            /// Where in a request the secret may be filled in
            injection_location: InjectionLocationParams,
        }
    }
}

/// A credential to store, with its secrets.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum CredentialAuthParams {
    /// OAuth, for an MCP server
    #[serde(rename = "mcp_oauth")]
    McpOauth(McpOAuthParams),
    /// A fixed bearer token, for an MCP server
    #[serde(rename = "static_bearer")]
    StaticBearer {
        /// The bearer token
        token: SecretString,
        /// URL of the MCP server that the credential is for
        mcp_server_url: String,
    },
    /// A secret behind an environment variable
    #[serde(rename = "environment_variable")]
    EnvironmentVariable(EnvironmentVariableParams),
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

/// A change to how a token endpoint is authenticated with.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum TokenEndpointAuthUpdate {
    /// HTTP Basic authentication
    #[serde(rename = "client_secret_basic")]
    ClientSecretBasic {
        /// OAuth client secret
        #[serde(default, skip_serializing_if = "FieldUpdate::is_missing")]
        client_secret: FieldUpdate<SecretString>,
    },
    /// The client secret in the request body
    #[serde(rename = "client_secret_post")]
    ClientSecretPost {
        /// OAuth client secret
        #[serde(default, skip_serializing_if = "FieldUpdate::is_missing")]
        client_secret: FieldUpdate<SecretString>,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

request_struct! {
    /// A change to how an access token is renewed.
    pub struct McpOAuthRefreshUpdate {
        optional {
            /// How to authenticate with the token endpoint
            token_endpoint_auth: TokenEndpointAuthUpdate,
        }
        clearable {
            /// Token used to get new access tokens
            refresh_token: SecretString,
            /// Who can see the environment
            scope: String,
        }
    }
}

request_struct! {
    /// A change to where a secret is filled in.
    pub struct InjectionLocationUpdate {
        optional {
            /// Whether the request body is searched for the placeholder
            body: bool,
            /// Whether the header values are searched for the placeholder
            header: bool,
        }
    }
}

/// A change to a stored credential.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum CredentialAuthUpdate {
    /// OAuth, for an MCP server
    #[serde(rename = "mcp_oauth")]
    McpOauth {
        /// OAuth access token
        #[serde(default, skip_serializing_if = "FieldUpdate::is_missing")]
        access_token: FieldUpdate<SecretString>,
        /// When the access token expires
        #[serde(default, skip_serializing_if = "FieldUpdate::is_missing")]
        expires_at: FieldUpdate<Timestamp>,
        /// How to renew the access token
        #[serde(default, skip_serializing_if = "FieldUpdate::is_missing")]
        refresh: FieldUpdate<McpOAuthRefreshUpdate>,
    },
    /// A fixed bearer token, for an MCP server
    #[serde(rename = "static_bearer")]
    StaticBearer {
        /// The bearer token
        #[serde(default, skip_serializing_if = "FieldUpdate::is_missing")]
        token: FieldUpdate<SecretString>,
    },
    /// A secret behind an environment variable
    #[serde(rename = "environment_variable")]
    EnvironmentVariable {
        /// Where in a request the secret may be filled in
        #[serde(default, skip_serializing_if = "Option::is_none")]
        injection_location: Option<InjectionLocationUpdate>,
        /// What can be reached over the network
        #[serde(default, skip_serializing_if = "FieldUpdate::is_missing")]
        networking: FieldUpdate<CredentialNetworkingParams>,
        /// The secret to fill in. It is never returned
        #[serde(default, skip_serializing_if = "FieldUpdate::is_missing")]
        secret_value: FieldUpdate<SecretString>,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

request_struct! {
    /// Settings for a new credential.
    pub struct CredentialCreateRequest {
        required {
            /// The credential itself. Secrets are never returned
            auth: CredentialAuthParams,
        }
        optional {
            /// Name shown to people
            display_name: String,
            /// Your own key-value pairs
            metadata: HashMap<String, String>,
        }
    }
}

request_struct! {
    /// Changes to a credential. Fields left out keep their value.
    pub struct CredentialUpdateRequest {
        optional {
            /// The credential itself. Secrets are never returned
            auth: CredentialAuthUpdate,
        }
        clearable {
            /// Name shown to people
            display_name: String,
            /// Your own key-value pairs
            metadata: HashMap<String, Option<String>>,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of credentials.
    pub struct CredentialListParams {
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
    /// Settings for a new vault.
    pub struct VaultCreateRequest {
        required {
            /// Name shown to people
            display_name: String,
        }
        optional {
            /// Your own key-value pairs
            metadata: HashMap<String, String>,
        }
    }
}

request_struct! {
    /// Changes to a vault. Fields left out keep their value.
    pub struct VaultUpdateRequest {
        clearable {
            /// Name shown to people
            display_name: String,
            /// Your own key-value pairs
            metadata: HashMap<String, Option<String>>,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of vaults.
    pub struct VaultListParams {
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

/// A page of vaults.
pub type VaultListResponse = TokenPage<Vault>;

/// A page of credentials.
pub type CredentialListResponse = TokenPage<Credential>;

page_params!(CredentialListParams, VaultListParams; optional CredentialListParams, VaultListParams);
