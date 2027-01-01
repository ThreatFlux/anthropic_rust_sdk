//! Encryption keys and storage of Google Cloud projects.

use crate::models::macros::{open_string_enum, open_tagged_enum, request_struct, response_struct};
use jiff::Timestamp;
use std::collections::HashMap;

response_struct! {
    /// A key that was replaced.
    pub struct GoogleRetiredKey {
        required {
            /// When this entry is removed. The key is needed until then
            expires_at: Timestamp,
            /// ID of the external key
            external_key_id: String,
            /// Region
            region: String,
        }
    }
}

response_struct! {
    /// A key that is in use in a region.
    pub struct GoogleCmekRegionActive {
        required {
            /// When it last became active
            validated_at: Timestamp,
        }
        optional {
            /// Key that the region uses now. It is the previous one while a replacement is
            /// pending or failed
            effective_external_key_id: String,
            /// What went wrong
            error: String,
            /// When the region last got a successful answer for the key
            last_checked_at: Timestamp,
        }
    }
}

open_tagged_enum! {
    /// State of the key of a region.
    #[derive(Debug, Clone, PartialEq)]
    pub enum GoogleCmekRegionStatus {
        /// Not set up
        #[serde(rename = "not_configured")]
        NotConfigured {
            /// Key that the region uses now. It is the previous one while a replacement is
            /// pending or failed
            #[serde(default, skip_serializing_if = "Option::is_none")]
            effective_external_key_id: Option<String>,
        },
        /// Not finished yet
        #[serde(rename = "pending")]
        Pending {
            /// Key that the region uses now. It is the previous one while a replacement is
            /// pending or failed
            #[serde(default, skip_serializing_if = "Option::is_none")]
            effective_external_key_id: Option<String>,
            /// What went wrong
            #[serde(default, skip_serializing_if = "Option::is_none")]
            error: Option<String>,
        },
        /// In use
        #[serde(rename = "active")]
        Active(GoogleCmekRegionActive),
        /// Failed
        #[serde(rename = "failed")]
        Failed {
            /// Key that the region uses now. It is the previous one while a replacement is
            /// pending or failed
            #[serde(default, skip_serializing_if = "Option::is_none")]
            effective_external_key_id: Option<String>,
            /// What went wrong
            error: String,
        },
        /// Suspended by Anthropic
        #[serde(rename = "suspended")]
        Suspended {
            /// Key that the region uses now. It is the previous one while a replacement is
            /// pending or failed
            #[serde(default, skip_serializing_if = "Option::is_none")]
            effective_external_key_id: Option<String>,
        },
    }
}

open_tagged_enum! {
    /// Whether your own keys encrypt the project's data.
    #[derive(Debug, Clone, PartialEq)]
    pub enum GoogleCmekControl {
        /// Switched off
        #[serde(rename = "disabled")]
        Disabled {
            /// Keys that were replaced
            retired_keys: Vec<GoogleRetiredKey>,
        },
        /// Switched on
        #[serde(rename = "enabled")]
        Enabled {
            /// ID of the external key, by region
            external_key_ids: HashMap<String, String>,
            /// Keys that were replaced
            retired_keys: Vec<GoogleRetiredKey>,
            /// Status
            status: HashMap<String, GoogleCmekRegionStatus>,
        },
    }
}

response_struct! {
    /// A bucket that was replaced.
    pub struct GoogleRetiredBucket {
        required {
            /// Name of the bucket
            bucket_name: String,
            /// When this entry is removed
            expires_at: Timestamp,
            /// Number of the Google Cloud project
            project_number: String,
            /// Region
            region: String,
        }
    }
}

response_struct! {
    /// The bucket of a region.
    pub struct GoogleStorageBucket {
        required {
            /// Name of the bucket
            bucket_name: String,
            /// Number of the Google Cloud project
            project_number: String,
        }
        optional {
            /// Cloud KMS key that the bucket uses
            kms_key_name: String,
            /// Location of the bucket
            location: String,
            /// ID of the project
            project_id: String,
        }
    }
}

response_struct! {
    /// The bucket in use, while a new one is not ready.
    pub struct GoogleEffectiveBucket {
        required {
            /// Name of the bucket
            bucket_name: String,
            /// Number of the Google Cloud project
            project_number: String,
        }
    }
}

open_string_enum! {
    /// A check that a bucket has to pass.
    pub enum GoogleStorageCheck {
        /// `bucket_settings`
        BucketSettings = "bucket_settings",
        /// `deletion_policy`
        DeletionPolicy = "deletion_policy",
        /// `encryption`
        Encryption = "encryption",
        /// `grant_mismatch`
        GrantMismatch = "grant_mismatch",
        /// `kms_key_refused`
        KmsKeyRefused = "kms_key_refused",
        /// `label_mismatch`
        LabelMismatch = "label_mismatch",
        /// `lifecycle_rules`
        LifecycleRules = "lifecycle_rules",
        /// `location_mismatch`
        LocationMismatch = "location_mismatch",
        /// `probe_failed`
        ProbeFailed = "probe_failed",
        /// `project_not_verified`
        ProjectNotVerified = "project_not_verified",
        /// `versioning`
        Versioning = "versioning",
    }
}

open_string_enum! {
    /// Kind of access that a check is about.
    pub enum GoogleStorageAccessRole {
        /// `ingest`
        Ingest = "ingest",
        /// `maintenance`
        Maintenance = "maintenance",
        /// `media_erasure`
        MediaErasure = "media_erasure",
        /// `read`
        Read = "read",
        /// `verify`
        Verify = "verify",
    }
}

response_struct! {
    /// A check that a bucket failed.
    pub struct GoogleStorageFailedCheck {
        required {
            /// Which check failed
            check: GoogleStorageCheck,
            /// What the problem is
            message: String,
        }
        optional {
            /// Which kind of access the check was about
            role: GoogleStorageAccessRole,
        }
    }
}

open_tagged_enum! {
    /// State of the bucket of a region.
    #[derive(Debug, Clone, PartialEq)]
    pub enum GoogleStorageRegionStatus {
        /// Not set up
        #[serde(rename = "not_configured")]
        NotConfigured {
            /// Bucket that the region uses now. It is the previous one while a replacement is
            /// pending or failed
            #[serde(default, skip_serializing_if = "Option::is_none")]
            effective_bucket: Option<GoogleEffectiveBucket>,
        },
        /// Not finished yet
        #[serde(rename = "pending")]
        Pending {
            /// Bucket that the region uses now. It is the previous one while a replacement is
            /// pending or failed
            #[serde(default, skip_serializing_if = "Option::is_none")]
            effective_bucket: Option<GoogleEffectiveBucket>,
            /// Checks that failed
            failed_checks: Vec<GoogleStorageFailedCheck>,
        },
        /// In use
        #[serde(rename = "active")]
        Active {
            /// Bucket that the region uses now. It is the previous one while a replacement is
            /// pending or failed
            #[serde(default, skip_serializing_if = "Option::is_none")]
            effective_bucket: Option<GoogleEffectiveBucket>,
            /// Checks that failed
            failed_checks: Vec<GoogleStorageFailedCheck>,
            /// When it last became active
            validated_at: Timestamp,
        },
        /// Failed
        #[serde(rename = "failed")]
        Failed {
            /// Bucket that the region uses now. It is the previous one while a replacement is
            /// pending or failed
            #[serde(default, skip_serializing_if = "Option::is_none")]
            effective_bucket: Option<GoogleEffectiveBucket>,
            /// Checks that failed
            failed_checks: Vec<GoogleStorageFailedCheck>,
        },
        /// Suspended by Anthropic
        #[serde(rename = "suspended")]
        Suspended {
            /// Bucket that the region uses now. It is the previous one while a replacement is
            /// pending or failed
            #[serde(default, skip_serializing_if = "Option::is_none")]
            effective_bucket: Option<GoogleEffectiveBucket>,
        },
    }
}

open_tagged_enum! {
    /// Whether the project's data is stored in your own buckets.
    #[derive(Debug, Clone, PartialEq)]
    pub enum GoogleStorageControl {
        /// Switched off
        #[serde(rename = "disabled")]
        Disabled {
            /// Buckets that were replaced
            retired_buckets: Vec<GoogleRetiredBucket>,
        },
        /// Switched on
        #[serde(rename = "enabled")]
        Enabled {
            /// The bucket, by region
            buckets: HashMap<String, GoogleStorageBucket>,
            /// Buckets that were replaced
            retired_buckets: Vec<GoogleRetiredBucket>,
            /// Status
            status: HashMap<String, GoogleStorageRegionStatus>,
        },
    }
}

response_struct! {
    /// Encryption keys and storage of a Google Cloud project.
    pub struct GoogleDataControls {
        required {
            /// Your own encryption keys
            cmek: GoogleCmekControl,
            /// Number of the Google Cloud project
            project_number: String,
            /// Your own storage buckets
            storage: GoogleStorageControl,
            /// When it was last changed
            updated_at: Timestamp,
        }
    }
}

open_tagged_enum! {
    /// Whether your own keys should encrypt the project's data.
    #[derive(Debug, Clone, PartialEq)]
    pub enum GoogleCmekControlParams {
        /// Switched off
        #[serde(rename = "disabled")]
        Disabled,
        /// Switched on
        #[serde(rename = "enabled")]
        Enabled {
            /// ID of the external key, by region
            #[serde(default, skip_serializing_if = "Option::is_none")]
            external_key_ids: Option<HashMap<String, Option<String>>>,
        },
    }
}

request_struct! {
    /// A Cloud Storage bucket.
    pub struct GoogleBucketReference {
        required {
            /// Name of the bucket
            bucket_name: String,
            /// Number of the Google Cloud project
            project_number: String,
        }
    }
}

open_tagged_enum! {
    /// Whether the project's data should be stored in your own buckets.
    #[derive(Debug, Clone, PartialEq)]
    pub enum GoogleStorageControlParams {
        /// Switched off
        #[serde(rename = "disabled")]
        Disabled,
        /// Switched on
        #[serde(rename = "enabled")]
        Enabled {
            /// The bucket, by region
            #[serde(default, skip_serializing_if = "Option::is_none")]
            buckets: Option<HashMap<String, Option<GoogleBucketReference>>>,
        },
    }
}

request_struct! {
    /// Changes to a project's Google data controls. Fields left out keep their value.
    pub struct GoogleDataControlsUpdateRequest {
        optional {
            /// Your own encryption keys
            cmek: GoogleCmekControlParams,
            /// Your own storage buckets
            storage: GoogleStorageControlParams,
        }
    }
}
