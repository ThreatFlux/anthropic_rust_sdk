//! Access bundles: credentials, domains, plugins and repositories.

use crate::api::resource::page_params;
use crate::models::macros::{open_string_enum, open_tagged_enum, request_struct, response_struct};
use crate::models::message::FieldUpdate;
use crate::models::secret::SecretString;
use jiff::Timestamp;

response_struct! {
    /// Instructions, credentials and access that Claude gets in some places in Slack.
    pub struct ClaudeTagBundle {
        required {
            /// ID
            id: String,
            /// When it was created
            created_at: Timestamp,
            /// Name shown to people
            display_name: String,
            /// When it was last changed
            updated_at: Timestamp,
        }
        optional {
            /// Description
            description: String,
            /// Instructions for Claude
            instructions: String,
        }
    }
}

response_struct! {
    /// A header that carries a credential.
    pub struct ClaudeTagBundleCredentialHeader {
        required {
            /// Name
            name: String,
        }
    }
}

response_struct! {
    /// OAuth with a signed token.
    pub struct ClaudeTagBundleJwtBearerAuth {
        required {
            /// Audience of the token
            audience: String,
            /// The token's `iss` claim
            issuer: String,
            /// How long each token is valid
            jwt_lifetime_seconds: i64,
            /// URL that issues new access tokens
            token_endpoint: String,
        }
        optional {
            /// The token's `scope` claim
            scope: String,
            /// The token's `sub` claim
            subject: String,
        }
    }
}

open_tagged_enum! {
    /// How a credential authenticates, without its secrets.
    #[derive(Debug, Clone, PartialEq)]
    pub enum ClaudeTagBundleCredentialAuth {
        /// A bearer token
        #[serde(rename = "bearer")]
        Bearer {
            /// Headers to send with requests
            headers: Vec<ClaudeTagBundleCredentialHeader>,
        },
        /// A user name and password
        #[serde(rename = "basic")]
        Basic,
        /// `anthropic_oidc`
        #[serde(rename = "anthropic_oidc")]
        AnthropicOidc,
        /// `aws_sigv4`
        #[serde(rename = "aws_sigv4")]
        AwsSigv4,
        /// `body_param`
        #[serde(rename = "body_param")]
        BodyParam,
        /// `gcp_service_account_key`
        #[serde(rename = "gcp_service_account_key")]
        GcpServiceAccountKey {
            /// OAuth scopes, separated by spaces
            scope: String,
            /// Email address of the Google Workspace user to act as. `None` acts as the service
            /// account
            #[serde(default, skip_serializing_if = "Option::is_none")]
            subject: Option<String>,
        },
        /// OAuth, for an MCP server
        #[serde(rename = "mcp_oauth")]
        McpOauth,
        /// `oauth2_authorization_code`
        #[serde(rename = "oauth2_authorization_code")]
        Oauth2AuthorizationCode,
        /// `oauth2_client_credentials`
        #[serde(rename = "oauth2_client_credentials")]
        Oauth2ClientCredentials,
        /// OAuth with a signed token.
        #[serde(rename = "oauth2_jwt_bearer")]
        Oauth2JwtBearer(ClaudeTagBundleJwtBearerAuth),
        /// `gcp_iap`
        #[serde(rename = "gcp_iap")]
        GcpIap,
    }
}

response_struct! {
    /// A credential in a bundle.
    pub struct ClaudeTagBundleCredential {
        required {
            /// ID
            id: String,
            /// Hosts that get the credential. `*.example.com` covers subdomains
            allowed_hosts: Vec<String>,
            /// How the credential authenticates
            auth: ClaudeTagBundleCredentialAuth,
            /// ID of the bundle
            bundle_id: String,
            /// When it was created
            created_at: Timestamp,
            /// Name shown to people
            display_name: String,
            /// Whether it can only be changed on claude.ai
            read_only: bool,
            /// When it was last changed
            updated_at: Timestamp,
        }
        optional {
            /// When it was last used
            last_used_at: Timestamp,
            /// Only paths that start with one of these get the credential
            path_prefixes: Vec<String>,
        }
    }
}

response_struct! {
    /// Confirms that a Claude tag bundle credential was deleted.
    pub struct DeletedClaudeTagBundleCredential {
        required {
            /// ID of the credential
            bundle_credential_id: String,
        }
    }
}

open_tagged_enum! {
    /// What happens to matching requests.
    #[derive(Debug, Clone, PartialEq)]
    pub enum ClaudeTagBundleDomainAction {
        /// Allow it
        #[serde(rename = "allow")]
        Allow,
        /// Block it
        #[serde(rename = "block")]
        Block,
    }
}

open_string_enum! {
    /// HTTP method.
    pub enum ClaudeTagBundleDomainMethod {
        /// `GET`
        GET = "GET",
        /// `HEAD`
        HEAD = "HEAD",
        /// `POST`
        POST = "POST",
        /// `PUT`
        PUT = "PUT",
        /// `PATCH`
        PATCH = "PATCH",
        /// `DELETE`
        DELETE = "DELETE",
        /// `OPTIONS`
        OPTIONS = "OPTIONS",
    }
}

request_struct! {
    /// Which requests a domain rule covers.
    pub struct ClaudeTagBundleDomainMatch {
        required {
            /// Hosts. `*.example.com` covers subdomains and `*` everything
            hosts: Vec<String>,
        }
        optional {
            /// A further condition, in CEL
            condition: String,
            /// HTTP methods. All of them when `None`
            methods: Vec<ClaudeTagBundleDomainMethod>,
            /// Regular expressions for the path. All paths when `None`
            path_patterns: Vec<String>,
            /// Ports. All of them when `None`
            ports: Vec<i64>,
        }
    }
}

response_struct! {
    /// A rule for the requests that Claude may send.
    pub struct ClaudeTagBundleDomain {
        required {
            /// ID
            id: String,
            /// What happens to matching requests
            action: ClaudeTagBundleDomainAction,
            /// ID of the bundle
            bundle_id: String,
            /// When it was created
            created_at: Timestamp,
            /// Which requests the rule covers
            #[serde(rename = "match")]
            matching: ClaudeTagBundleDomainMatch,
            /// Whether it can only be changed on claude.ai
            read_only: bool,
            /// When it was last changed
            updated_at: Timestamp,
        }
    }
}

response_struct! {
    /// Confirms that a Claude tag bundle domain was deleted.
    pub struct DeletedClaudeTagBundleDomain {
        required {
            /// ID of the domain rule
            bundle_domain_id: String,
        }
    }
}

response_struct! {
    /// The plugins in a bundle.
    pub struct ClaudeTagBundlePlugins {
        required {
            /// ID of the bundle
            bundle_id: String,
            /// IDs of the plugins, in order
            plugin_ids: Vec<String>,
        }
    }
}

response_struct! {
    /// The repositories that a bundle gives access to.
    pub struct ClaudeTagBundleRepositories {
        required {
            /// ID of the bundle
            bundle_id: String,
            /// Repositories that Claude can read, as `owner/repo` or `owner/*`
            read_only_repositories: Vec<String>,
            /// Repositories that Claude can write to, as `owner/repo` or `owner/*`
            repositories: Vec<String>,
        }
    }
}

open_tagged_enum! {
    /// A place in Slack that a bundle applies to.
    #[derive(Debug, Clone, PartialEq)]
    pub enum ClaudeTagBundleTarget {
        /// A Slack channel
        #[serde(rename = "slack_channel")]
        SlackChannel {
            /// ID
            id: String,
            /// When it was created
            created_at: Timestamp,
            /// ID of the Slack channel
            slack_channel_id: String,
        },
        /// A Slack workspace
        #[serde(rename = "slack_workspace")]
        SlackWorkspace {
            /// ID
            id: String,
            /// When it was created
            created_at: Timestamp,
            /// ID of the Slack workspace
            slack_workspace_id: String,
        },
    }
}

response_struct! {
    /// Confirms that a Claude tag bundle target was deleted.
    pub struct DeletedClaudeTagBundleTarget {
        required {
            /// ID
            id: String,
            /// ID of the target
            bundle_target_id: String,
        }
    }
}

request_struct! {
    /// A header to send, with its secret value.
    pub struct ClaudeTagBundleCredentialHeaderParams {
        required {
            /// Name
            name: String,
            /// Value
            value: SecretString,
        }
    }
}

request_struct! {
    /// OAuth with a signed token, and the key to sign with.
    pub struct ClaudeTagBundleJwtBearerAuthParams {
        required {
            /// Audience of the token
            audience: String,
            /// The token's `iss` claim
            issuer: String,
            /// RSA private key in PEM format
            private_key: SecretString,
            /// URL that issues new access tokens
            token_endpoint: String,
        }
        optional {
            /// How long each token is valid
            jwt_lifetime_seconds: i64,
            /// The token's `scope` claim
            scope: String,
            /// The token's `sub` claim
            subject: String,
        }
    }
}

open_tagged_enum! {
    /// How a new credential authenticates, with its secrets.
    #[derive(Debug, Clone, PartialEq)]
    pub enum ClaudeTagBundleCredentialAuthParams {
        /// A bearer token
        #[serde(rename = "bearer")]
        Bearer {
            /// Headers to send with requests
            headers: Vec<ClaudeTagBundleCredentialHeaderParams>,
        },
        /// A user name and password
        #[serde(rename = "basic")]
        Basic {
            /// Password
            password: SecretString,
            /// User name. It is never returned
            username: SecretString,
        },
        /// `gcp_service_account_key`
        #[serde(rename = "gcp_service_account_key")]
        GcpServiceAccountKey {
            /// The JSON key file of the service account. It is never returned
            key: SecretString,
            /// OAuth scopes, separated by spaces
            scope: String,
            /// Email address of the Google Workspace user to act as. `None` acts as the service
            /// account
            #[serde(default, skip_serializing_if = "Option::is_none")]
            subject: Option<String>,
        },
        /// OAuth with a signed token, and the key to sign with.
        #[serde(rename = "oauth2_jwt_bearer")]
        Oauth2JwtBearer(ClaudeTagBundleJwtBearerAuthParams),
    }
}

request_struct! {
    /// Changes to OAuth with a signed token.
    pub struct ClaudeTagBundleJwtBearerAuthUpdate {
        optional {
            /// Audience of the token
            audience: String,
            /// The token's `iss` claim
            issuer: String,
            /// RSA private key in PEM format
            private_key: SecretString,
            /// URL that issues new access tokens
            token_endpoint: String,
        }
        clearable {
            /// How long each token is valid
            jwt_lifetime_seconds: i64,
            /// The token's `scope` claim
            scope: String,
            /// The token's `sub` claim
            subject: String,
        }
    }
}

open_tagged_enum! {
    /// A change to how a credential authenticates.
    #[derive(Debug, Clone, PartialEq)]
    pub enum ClaudeTagBundleCredentialAuthUpdate {
        /// A bearer token
        #[serde(rename = "bearer")]
        Bearer {
            /// Headers to send with requests
            headers: Vec<ClaudeTagBundleCredentialHeaderParams>,
        },
        /// A user name and password
        #[serde(rename = "basic")]
        Basic {
            /// Password
            password: SecretString,
            /// User name. It is never returned
            username: SecretString,
        },
        /// `gcp_service_account_key`
        #[serde(rename = "gcp_service_account_key")]
        GcpServiceAccountKey {
            /// The JSON key file of the service account. It is never returned
            #[serde(default, skip_serializing_if = "Option::is_none")]
            key: Option<SecretString>,
            /// OAuth scopes, separated by spaces
            #[serde(default, skip_serializing_if = "Option::is_none")]
            scope: Option<String>,
            /// Email address of the Google Workspace user to act as. A field left out keeps the
            /// stored user, and `FieldUpdate::Null` removes it, to act as the service account
            #[serde(default, skip_serializing_if = "FieldUpdate::is_missing")]
            subject: FieldUpdate<String>,
        },
        /// Changes to OAuth with a signed token.
        #[serde(rename = "oauth2_jwt_bearer")]
        Oauth2JwtBearer(ClaudeTagBundleJwtBearerAuthUpdate),
    }
}

request_struct! {
    /// Changes to which requests a domain rule covers.
    pub struct ClaudeTagBundleDomainMatchUpdate {
        optional {
            /// Hosts. `*.example.com` covers subdomains and `*` everything
            hosts: Vec<String>,
        }
        clearable {
            /// HTTP methods, as the whole list. `FieldUpdate::Null` covers all of them
            methods: Vec<ClaudeTagBundleDomainMethod>,
            /// Regular expressions for the path, as the whole list. `FieldUpdate::Null` covers
            /// all paths
            path_patterns: Vec<String>,
            /// Ports, as the whole list. `FieldUpdate::Null` covers all of them, which a rule
            /// that allows requests cannot do
            ports: Vec<i64>,
        }
    }
}

open_tagged_enum! {
    /// A place in Slack to apply a bundle to.
    #[derive(Debug, Clone, PartialEq)]
    pub enum ClaudeTagBundleTargetParams {
        /// A Slack channel
        #[serde(rename = "slack_channel")]
        SlackChannel {
            /// ID of the Slack channel
            slack_channel_id: String,
        },
        /// A Slack workspace
        #[serde(rename = "slack_workspace")]
        SlackWorkspace {
            /// ID of the Slack workspace
            slack_workspace_id: String,
        },
    }
}

request_struct! {
    /// Settings for a new Claude tag bundle.
    pub struct ClaudeTagBundleCreateRequest {
        required {
            /// Name shown to people
            display_name: String,
        }
        optional {
            /// Description
            description: String,
            /// Instructions for Claude
            instructions: String,
        }
    }
}

request_struct! {
    /// Changes to a Claude tag bundle. Fields left out keep their value.
    pub struct ClaudeTagBundleUpdateRequest {
        optional {
            /// Name shown to people
            display_name: String,
        }
        clearable {
            /// Description
            description: String,
            /// Instructions for Claude
            instructions: String,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of Claude tag bundles.
    pub struct ClaudeTagBundleListParams {
        optional {
            /// Page size
            limit: u32,
            /// Token from the previous page's `next_page`
            page: String,
        }
    }
}

request_struct! {
    /// Settings for a new Claude tag bundle credential.
    pub struct ClaudeTagBundleCredentialCreateRequest {
        required {
            /// Hosts that get the credential. `*.example.com` covers subdomains
            allowed_hosts: Vec<String>,
            /// How the credential authenticates
            auth: ClaudeTagBundleCredentialAuthParams,
            /// Name shown to people
            display_name: String,
        }
        optional {
            /// Only paths that start with one of these get the credential
            path_prefixes: Vec<String>,
        }
    }
}

request_struct! {
    /// Changes to a Claude tag bundle credential. Fields left out keep their value.
    pub struct ClaudeTagBundleCredentialUpdateRequest {
        optional {
            /// Hosts that get the credential. `*.example.com` covers subdomains
            allowed_hosts: Vec<String>,
            /// How the credential authenticates
            auth: ClaudeTagBundleCredentialAuthUpdate,
            /// Name shown to people
            display_name: String,
        }
        clearable {
            /// Only paths that start with one of these get the credential
            path_prefixes: Vec<String>,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of Claude tag bundle credentials.
    pub struct ClaudeTagBundleCredentialListParams {
        optional {
            /// Page size
            limit: u32,
            /// Token from the previous page's `next_page`
            page: String,
        }
    }
}

request_struct! {
    /// Settings for a new Claude tag bundle domain.
    pub struct ClaudeTagBundleDomainCreateRequest {
        required {
            /// What happens to matching requests
            action: ClaudeTagBundleDomainAction,
            /// Which requests the rule covers
            #[serde(rename = "match")]
            matching: ClaudeTagBundleDomainMatch,
        }
    }
}

request_struct! {
    /// Changes to a Claude tag bundle domain. Fields left out keep their value.
    pub struct ClaudeTagBundleDomainUpdateRequest {
        optional {
            /// What happens to matching requests
            action: ClaudeTagBundleDomainAction,
            /// Which requests the rule covers
            #[serde(rename = "match")]
            matching: ClaudeTagBundleDomainMatchUpdate,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of Claude tag bundle domains.
    pub struct ClaudeTagBundleDomainListParams {
        optional {
            /// Page size
            limit: u32,
            /// Token from the previous page's `next_page`
            page: String,
        }
    }
}

request_struct! {
    /// Changes to a Claude tag bundle plugins. Fields left out keep their value.
    pub struct ClaudeTagBundlePluginsUpdateRequest {
        clearable {
            /// IDs of the plugins, in order
            plugin_ids: Vec<String>,
        }
    }
}

request_struct! {
    /// Changes to a Claude tag bundle repositories. Fields left out keep their value.
    pub struct ClaudeTagBundleRepositoriesUpdateRequest {
        clearable {
            /// Repositories that Claude can read, as `owner/repo` or `owner/*`
            read_only_repositories: Vec<String>,
            /// Repositories that Claude can write to, as `owner/repo` or `owner/*`
            repositories: Vec<String>,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of Claude tag bundle targets.
    pub struct ClaudeTagBundleTargetListParams {
        optional {
            /// Page size
            limit: u32,
            /// Token from the previous page's `next_page`
            page: String,
        }
    }
}

page_params!(ClaudeTagBundleCredentialListParams, ClaudeTagBundleDomainListParams, ClaudeTagBundleListParams, ClaudeTagBundleTargetListParams; optional ClaudeTagBundleCredentialListParams, ClaudeTagBundleDomainListParams, ClaudeTagBundleListParams, ClaudeTagBundleTargetListParams);
