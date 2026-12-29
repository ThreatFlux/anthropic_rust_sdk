//! Your own encryption keys.

use crate::api::resource::page_params;
use crate::models::macros::{open_string_enum, request_struct, response_struct};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Whether a workspace uses a key.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum ExternalKeyAttachment {
    /// In use by a workspace
    #[serde(rename = "attached")]
    Attached,
    /// Not in use
    #[serde(rename = "unattached")]
    Unattached,
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

request_struct! {
    /// A key in Azure Key Vault.
    pub struct AzureExternalKeyConfig {
        required {
            /// Name of the key in the vault
            key_name: String,
            /// ID of the Azure tenant
            tenant_id: String,
            /// URI of the vault
            vault_uri: String,
        }
        optional {
            /// ID of the application registration, if it is your own
            client_id: String,
        }
    }
}

/// A key in a cloud provider's key service.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum ExternalKeyProviderConfig {
    /// Amazon Web Services
    #[serde(rename = "aws")]
    Aws {
        /// ARN of the KMS key
        kms_arn: String,
        /// Region
        #[serde(default, skip_serializing_if = "Option::is_none")]
        region: Option<String>,
        /// ARN of the IAM role
        #[serde(default, skip_serializing_if = "Option::is_none")]
        role_arn: Option<String>,
    },
    /// Google Cloud
    #[serde(rename = "gcp")]
    Gcp {
        /// Name of the key in the vault
        key_name: String,
    },
    /// Microsoft Azure
    #[serde(rename = "azure")]
    Azure(AzureExternalKeyConfig),
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

response_struct! {
    /// An encryption key of your own.
    pub struct ExternalKey {
        required {
            /// ID
            id: String,
            /// Whether a workspace uses it
            attachment: ExternalKeyAttachment,
            /// When it was created
            created_at: Timestamp,
            /// Geography that the key is used in
            geo: String,
            /// Where it is, and how to reach it
            provider_config: ExternalKeyProviderConfig,
            /// When it was last changed
            updated_at: Timestamp,
        }
        optional {
            /// Name shown to people
            display_name: String,
            /// ID of the user profile
            user_profile_id: String,
        }
    }
}

response_struct! {
    /// Confirms that an external key was deleted.
    pub struct DeletedExternalKey {
        required {
            /// ID
            id: String,
            /// ID of the external key
            external_key_id: String,
        }
    }
}

open_string_enum! {
    /// Whether Anthropic can use a key.
    pub enum ExternalKeyValidationStatus {
        /// It failed
        Failure = "failure",
        /// It worked
        Success = "success",
    }
}

response_struct! {
    /// Result of checking a key.
    pub struct ExternalKeyValidation {
        required {
            /// Status
            status: ExternalKeyValidationStatus,
        }
        optional {
            /// What went wrong
            error: String,
        }
    }
}

open_string_enum! {
    /// Geography that a key is used in.
    pub enum ExternalKeyGeo {
        /// `us`
        Us = "us",
    }
}

request_struct! {
    /// Settings for a new external key.
    pub struct ExternalKeyCreateRequest {
        required {
            /// Where it is, and how to reach it
            provider_config: ExternalKeyProviderConfig,
        }
        optional {
            /// Name shown to people
            display_name: String,
            /// Geography that the key is used in
            geo: ExternalKeyGeo,
            /// ID of the user profile
            user_profile_id: String,
        }
    }
}

request_struct! {
    /// Changes to an external key. Fields left out keep their value.
    pub struct ExternalKeyUpdateRequest {
        clearable {
            /// Name shown to people
            display_name: String,
            /// Geography that the key is used in
            geo: ExternalKeyGeo,
            /// Where it is, and how to reach it
            provider_config: ExternalKeyProviderConfig,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of external keies.
    pub struct ExternalKeyListParams {
        optional {
            /// Page size
            limit: u32,
            /// Token from the previous page's `next_page`
            page: String,
        }
    }
}

page_params!(ExternalKeyListParams; optional ExternalKeyListParams);
