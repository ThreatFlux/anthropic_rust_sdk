//! Storage in your own buckets.

use crate::api::resource::page_params;
use crate::models::macros::{request_struct, response_struct};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A bucket at a cloud provider.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum ExternalStorageProviderConfig {
    /// Amazon Web Services
    #[serde(rename = "aws")]
    Aws {
        /// ID of the AWS account
        account_id: String,
        /// Name of the bucket
        bucket_name: String,
        /// Region
        region: String,
    },
    /// Google Cloud
    #[serde(rename = "gcp")]
    Gcp {
        /// Name of the bucket
        bucket_name: String,
        /// Number of the Google Cloud project
        project_number: String,
        /// Region
        region: String,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

/// Status of a bucket.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum ExternalStorageStatus {
    /// Not checked yet
    #[serde(rename = "pending_configuration")]
    PendingConfiguration,
    /// Ready to be activated
    #[serde(rename = "available")]
    Available {
        /// Whether the last check passed
        healthy: bool,
        /// When the last check ran
        last_checked_at: Timestamp,
    },
    /// In use
    #[serde(rename = "active")]
    Active {
        /// Whether the last check passed
        healthy: bool,
        /// When the last check ran
        last_checked_at: Timestamp,
    },
    /// Being replaced
    #[serde(rename = "draining")]
    Draining {
        /// Whether the last check passed
        healthy: bool,
        /// When the last check ran
        last_checked_at: Timestamp,
        /// Whether removal has begun, which cannot be undone
        removal_started: bool,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

response_struct! {
    /// A bucket of your own for Anthropic to store data in.
    pub struct ExternalStorage {
        required {
            /// ID
            id: String,
            /// When it was created
            created_at: Timestamp,
            /// Where it is, and how to reach it
            provider_config: ExternalStorageProviderConfig,
            /// Status
            status: ExternalStorageStatus,
            /// When it was last changed
            updated_at: Timestamp,
        }
        optional {
            /// Name shown to people
            display_name: String,
            /// Version of the setup template that was used
            setup_template_version: String,
            /// ID of the user profile
            user_profile_id: String,
        }
    }
}

response_struct! {
    /// Confirms that an external storage was deleted.
    pub struct DeletedExternalStorage {
        required {
            /// ID
            id: String,
            /// ID of the external storage
            external_storage_id: String,
        }
    }
}

request_struct! {
    /// Settings for a new external storage.
    pub struct ExternalStorageCreateRequest {
        required {
            /// Where it is, and how to reach it
            provider_config: ExternalStorageProviderConfig,
        }
        optional {
            /// Name shown to people
            display_name: String,
            /// ID of the user profile
            user_profile_id: String,
        }
    }
}

request_struct! {
    /// Changes to an external storage. Fields left out keep their value.
    pub struct ExternalStorageUpdateRequest {
        required {
            /// Name shown to people
            display_name: Option<String>,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of external storages.
    pub struct ExternalStorageListParams {
        optional {
            /// Page size
            limit: u32,
            /// Token from the previous page's `next_page`
            page: String,
            /// Only the storage of these user profiles
            user_profile_ids: Vec<String>,
        }
    }
}

page_params!(ExternalStorageListParams; optional ExternalStorageListParams);
