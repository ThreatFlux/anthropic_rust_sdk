//! MCP Tunnels API models (research preview: mcp-tunnels-2026-06-22).

use super::{macros::response_struct, secret::SecretString};
use crate::types::{Pagination, TokenPage};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};

response_struct! {
    /// An MCP tunnel.
    #[derive(Eq)]
    pub struct Tunnel {
        required {
            /// ID
            id: String,
            /// When it was created
            created_at: Timestamp,
            /// Hostname whose subdomains are routed through the tunnel
            domain: String,
            /// Object type, `tunnel`
            #[serde(rename = "type")]
            object_type: String,
        }
        optional {
            /// When it was archived
            archived_at: Timestamp,
            /// Name shown to people
            display_name: String,
        }
    }
}

response_struct! {
    /// A tunnel connector token.
    #[derive(Eq)]
    pub struct TunnelToken {
        required {
            /// ID of this token value, which changes on rotation
            id: String,
            /// The token that a connector runs the tunnel with
            tunnel_token: SecretString,
            /// Object type, `tunnel_token`
            #[serde(rename = "type")]
            object_type: String,
        }
    }
}

response_struct! {
    /// A public CA certificate registered on a tunnel.
    #[derive(Eq)]
    pub struct TunnelCertificate {
        required {
            /// ID
            id: String,
            /// When it was registered
            created_at: Timestamp,
            /// SHA-256 of the DER encoding, in lowercase hex
            fingerprint: String,
            /// The tunnel it belongs to
            tunnel_id: String,
            /// Object type, `tunnel_certificate`
            #[serde(rename = "type")]
            object_type: String,
        }
        optional {
            /// When it was archived
            archived_at: Timestamp,
            /// When it expires, if it does
            expires_at: Timestamp,
        }
    }
}

/// Request body for creating a tunnel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct TunnelCreateRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
}

impl TunnelCreateRequest {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn display_name(mut self, display_name: impl Into<String>) -> Self {
        self.display_name = Some(display_name.into());
        self
    }
}

/// Request body for rotating a tunnel token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct TunnelRotateTokenRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

impl TunnelRotateTokenRequest {
    /// Create a request without a reason.
    pub fn new() -> Self {
        Self::default()
    }

    /// Record why the token is rotated, for the audit log.
    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = Some(reason.into());
        self
    }
}

/// Request body for registering a CA certificate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TunnelCertificateCreateRequest {
    pub ca_certificate_pem: String,
}

impl TunnelCertificateCreateRequest {
    pub fn new(ca_certificate_pem: impl Into<String>) -> Self {
        Self {
            ca_certificate_pem: ca_certificate_pem.into(),
        }
    }
}

/// Parameters for listing tunnels.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TunnelListParams {
    pub pagination: Option<Pagination>,
    pub include_archived: Option<bool>,
}

impl TunnelListParams {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn pagination(mut self, pagination: Pagination) -> Self {
        self.pagination = Some(pagination);
        self
    }

    pub fn include_archived(mut self, include_archived: bool) -> Self {
        self.include_archived = Some(include_archived);
        self
    }
}

pub type TunnelListResponse = TokenPage<Tunnel>;
pub type TunnelCertificateListResponse = TokenPage<TunnelCertificate>;
