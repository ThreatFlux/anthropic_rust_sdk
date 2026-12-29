//! User profiles: the end customers that a platform sends requests for.

use crate::api::resource::page_params;
use crate::models::common::SortOrder;
use crate::models::macros::{open_string_enum, request_struct, response_struct};
use crate::models::secret::SecretString;
use crate::types::TokenPage;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

open_string_enum! {
    /// How a platform uses the API for the entity behind a profile.
    pub enum UserProfileAccessType {
        /// An end user of the platform's own product
        Application = "application",
        /// A company that the platform resells access to
        Passthrough = "passthrough",
    }
}

open_string_enum! {
    /// State of an entity's account with the platform.
    pub enum ExternalAccountStatus {
        /// In good standing
        Active = "active",
        /// Restricted for now
        Suspended = "suspended",
        /// Barred
        Blocked = "blocked",
    }
}

open_string_enum! {
    /// Kind of entity behind a profile.
    pub enum ExternalEntityType {
        /// A person
        Individual = "individual",
        /// A company
        Business = "business",
        /// A non-profit organization
        NonProfit = "non_profit",
        /// A government body
        Government = "government",
    }
}

request_struct! {
    /// What the platform states about the entity behind a profile.
    ///
    /// A value that has been set can be replaced but not cleared.
    pub struct ExternalUserDetails {
        optional {
            /// State of the entity's account with the platform
            account_status: ExternalAccountStatus,
            /// Two-letter country code in upper case
            country: String,
            /// Hash of the email address, made by the platform
            email_hash: String,
            /// Kind of entity
            entity_type: ExternalEntityType,
            /// Hash of the name, made by the platform
            name_hash: String,
            /// When the entity opened its account with the platform
            onboarded_at: Timestamp,
            /// The platform's own ID for the entity
            reference_id: String,
        }
    }
}

/// How the platform established that a profile meets a policy.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[non_exhaustive]
pub enum PolicyAttestation {
    /// The entity is in a version of the policy's eligibility list
    List {
        /// ID of that version
        eligibility_list_id: String,
    },
    /// The platform applied the policy's definition itself
    Policy,
    /// Not stated. Responses only
    Unspecified,
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

open_string_enum! {
    /// Whether Anthropic limits what it serves to the entity.
    pub enum UserProfileEnforcementStatus {
        /// No limit
        Unrestricted = "unrestricted",
        /// Limited while an identity check is under review
        Pending = "pending",
        /// Limited
        Restricted = "restricted",
        /// Not served
        Banned = "banned",
    }
}

open_string_enum! {
    /// What the end user can do about an enforcement action.
    pub enum EnforcementNextStep {
        /// Pass an identity check
        Verify = "verify",
    }
}

open_string_enum! {
    /// Why Anthropic opened an enforcement action.
    pub enum EnforcementReason {
        /// The end user is in a region that is not served
        UnsupportedRegion = "unsupported_region",
        /// Fraud or abuse
        FraudOrAbuse = "fraud_or_abuse",
        /// Severe harm
        HighHarm = "high_harm",
        /// A breach of the usage policy
        UsagePolicyViolation = "usage_policy_violation",
        /// Someone else may be using the account
        AccountCompromise = "account_compromise",
        /// Not stated
        Unspecified = "unspecified",
    }
}

response_struct! {
    /// Details of an enforcement action.
    pub struct EnforcementActionDetails {
        required {
            /// ID, stable while the action is open
            id: String,
            /// When the action was opened
            opened_at: Timestamp,
            /// Why it was opened
            reason: EnforcementReason,
        }
        optional {
            /// What the end user can do now, or `None` for nothing
            action: EnforcementNextStep,
            /// When the action ends by itself, or `None`
            expires_at: Timestamp,
        }
    }
}

/// A limit that Anthropic has placed on an entity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[non_exhaustive]
pub enum EnforcementAction {
    /// The end user is served in part or not at all until this is resolved
    Restriction(EnforcementActionDetails),
    /// The end user is no longer served
    Ban(EnforcementActionDetails),
    /// A kind this SDK does not know. Treat it as a restriction
    #[serde(untagged)]
    Unknown(Value),
}

open_string_enum! {
    /// Standing in one of Anthropic's programs.
    pub enum ProgramStatus {
        /// In the program
        Active = "active",
        /// Not yet in the program
        Pending = "pending",
        /// Declined or withdrawn
        Rejected = "rejected",
    }
}

open_string_enum! {
    /// Whether a part of a program applies.
    pub enum ProgramAccessStatus {
        /// It applies
        Active = "active",
        /// It does not apply
        Inactive = "inactive",
    }
}

response_struct! {
    /// A tier or feature of a program.
    pub struct ProgramAccess {
        required {
            /// Whether it applies to the profile
            status: ProgramAccessStatus,
        }
    }
}

response_struct! {
    /// What a request must allow to use the Cyber Verification Program.
    pub struct CyberProgramRequirements {
        required {
            /// Anthropic can retain the request's data
            data_retention: bool,
            /// People at Anthropic can review the retained data
            human_review: bool,
        }
    }
}

response_struct! {
    /// Standing in the Cyber Verification Program.
    pub struct CyberProgram {
        required {
            /// Standing in the program
            status: ProgramStatus,
            /// Tiers by key: `a`, `b` and `c`. Empty in a list of profiles
            tiers: HashMap<String, ProgramAccess>,
        }
        optional {
            /// What a request must allow, or `None` without an active tier
            requirements: CyberProgramRequirements,
        }
    }
}

response_struct! {
    /// Standing in Enterprise Frontier Safeguards.
    pub struct EfsProgram {
        required {
            /// Features by key
            features: HashMap<String, ProgramAccess>,
            /// Standing in the program
            status: ProgramStatus,
        }
    }
}

response_struct! {
    /// A profile's standing in Anthropic's programs.
    pub struct UserProfilePrograms {
        optional {
            /// Cyber Verification Program
            cyber: CyberProgram,
            /// Enterprise Frontier Safeguards
            efs: EfsProgram,
        }
    }
}

response_struct! {
    /// An entity that a platform sends requests for.
    ///
    /// The optional fields other than `name` are absent when a request selects
    /// an older version with a `user-profiles-…` beta header. What only those
    /// versions return is in `extra`.
    pub struct UserProfile {
        required {
            /// ID
            id: String,
            /// When it was created
            created_at: Timestamp,
            /// When it was last changed
            updated_at: Timestamp,
        }
        optional {
            /// How the platform uses the API for the entity
            access_type: UserProfileAccessType,
            /// Limits that Anthropic has placed on the entity
            enforcement_actions: Vec<EnforcementAction>,
            /// The limits summed up
            enforcement_status: UserProfileEnforcementStatus,
            /// What the platform states about the entity
            external_user_details: ExternalUserDetails,
            /// Your own key-value pairs
            metadata: HashMap<String, String>,
            /// Name of the entity
            name: String,
            /// Attestations by policy key. Complete only with
            /// [`beta_headers::EFS_ATTESTATION`](crate::client::beta_headers::EFS_ATTESTATION)
            policy_attestations: HashMap<String, PolicyAttestation>,
            /// Standing in Anthropic's programs
            programs: UserProfilePrograms,
        }
    }
}

response_struct! {
    /// Confirms that a user profile was deleted.
    pub struct DeletedUserProfile {
        required {
            /// ID of the deleted profile
            user_profile_id: String,
        }
        optional {
            /// The same ID under its older name
            id: String,
        }
    }
}

request_struct! {
    /// Creates a user profile.
    pub struct UserProfileCreateRequest {
        optional {
            /// How the platform uses the API for the entity
            access_type: UserProfileAccessType,
            /// What the platform states about the entity
            external_user_details: ExternalUserDetails,
            /// Up to 16 key-value pairs of your own
            metadata: HashMap<String, String>,
            /// Name of the entity
            name: String,
            /// Attestations by policy key. The SDK adds the beta header
            policy_attestations: HashMap<String, PolicyAttestation>,
        }
    }
}

request_struct! {
    /// Changes a user profile.
    pub struct UserProfileUpdateRequest {
        optional {
            /// How the platform uses the API for the entity
            access_type: UserProfileAccessType,
            /// Details to replace. The others keep their value
            external_user_details: ExternalUserDetails,
            /// Pairs to add or replace. An empty value removes its key
            metadata: HashMap<String, String>,
            /// Name of the entity
            name: String,
            /// Attestations to add or replace, by policy key. `None` withdraws
            /// one. The SDK adds the beta header
            policy_attestations: HashMap<String, Option<PolicyAttestation>>,
        }
    }
}

open_string_enum! {
    /// What a list of user profiles is sorted by.
    pub enum UserProfileOrderBy {
        /// Time of creation
        CreatedAt = "created_at",
        /// Name, with unnamed profiles last
        Name = "name",
    }
}

request_struct! {
    /// Filters and paging for a list of user profiles.
    pub struct UserProfileListParams {
        optional {
            /// Only profiles with one of these statuses. A page can then be
            /// short or empty although more follow
            enforcement_status: Vec<UserProfileEnforcementStatus>,
            /// Page size
            limit: u32,
            /// Sort direction
            order: SortOrder,
            /// What to sort by
            order_by: UserProfileOrderBy,
            /// Token from the previous page's `next_page`
            page: String,
        }
    }
}

/// A page of user profiles.
pub type UserProfileListResponse = TokenPage<UserProfile>;

response_struct! {
    /// A link for an end customer to enroll in a program, on Claude Platform
    /// on AWS.
    pub struct EnrollmentUrl {
        required {
            /// When the link stops working
            expires_at: Timestamp,
            /// The link. Anyone who has it can open it
            url: SecretString,
        }
    }
}

/// What the person who opens an action URL does there.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[non_exhaustive]
pub enum UserProfileAction {
    /// Enroll the end user in a program
    EnrollEndUser,
    /// A kind this SDK does not know, sent as it is
    #[serde(untagged)]
    Unknown(Value),
}

request_struct! {
    /// Creates an action URL.
    pub struct ActionUrlCreateRequest {
        required {
            /// What the person who opens the link does there
            action: UserProfileAction,
        }
    }
}

response_struct! {
    /// A link for the person who takes an action on a user profile.
    pub struct ActionUrl {
        required {
            /// When the link stops working
            expires_at: Timestamp,
            /// The link. Anyone who has it can open it
            url: SecretString,
        }
    }
}

response_struct! {
    /// Length and hash of an eligibility list's file.
    pub struct EligibilityListFile {
        required {
            /// SHA-256 in lower-case hexadecimal
            sha256: String,
            /// Length in bytes
            size_bytes: u64,
        }
    }
}

response_struct! {
    /// One version of the list of organizations that meet a policy.
    pub struct EligibilityList {
        required {
            /// ID of this version
            id: String,
            /// When this version was published
            created_at: Timestamp,
            /// What to check a download against
            file: EligibilityListFile,
            /// Key of the policy
            policy: String,
        }
    }
}

request_struct! {
    /// Which eligibility list to list the versions of, and paging.
    pub struct EligibilityListListParams {
        required {
            /// Key of the policy
            policy: String,
        }
        optional {
            /// Page size
            limit: u32,
            /// Token from the previous page's `next_page`
            page: String,
        }
    }
}

/// A page of versions of an eligibility list, newest first.
pub type EligibilityListListResponse = TokenPage<EligibilityList>;

page_params!(EligibilityListListParams, UserProfileListParams; optional UserProfileListParams);

open_string_enum! {
    /// State of a data control in one region.
    pub enum DataControlState {
        /// Nothing is set for the region
        NotConfigured = "not_configured",
        /// What is set is being checked
        Pending = "pending",
        /// What is set applies
        Active = "active",
        /// What is set failed its checks. Send it again to restart them
        Failed = "failed",
        /// Anthropic's approval is withdrawn or paused
        Suspended = "suspended",
    }
}

response_struct! {
    /// An encryption key that a region no longer uses.
    pub struct RetiredKey {
        required {
            /// When this entry is removed
            expires_at: Timestamp,
            /// ID of the external key
            external_key_id: String,
            /// Code of the region
            region: String,
        }
    }
}

response_struct! {
    /// State of the encryption key in one region.
    pub struct CmekRegionStatus {
        required {
            /// Where the region stands
            #[serde(rename = "type")]
            state: DataControlState,
        }
        optional {
            /// Key that the region applies now. It is the previous one while a
            /// replacement is pending or failed
            effective_external_key_id: String,
            /// Why the key was refused
            error: String,
            /// When the region last reached the key
            last_checked_at: Timestamp,
            /// When the state last became active
            validated_at: Timestamp,
        }
    }
}

/// Customer-managed encryption keys of a profile, on Google Cloud.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[non_exhaustive]
pub enum CmekControl {
    /// Off
    Disabled {
        /// Keys that regions used before
        retired_keys: Vec<RetiredKey>,
    },
    /// On, with a key for one region or more
    Enabled {
        /// ID of the external key by region code
        external_key_ids: HashMap<String, String>,
        /// Keys that regions used before
        retired_keys: Vec<RetiredKey>,
        /// State by region code
        status: HashMap<String, CmekRegionStatus>,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

request_struct! {
    /// Names a Cloud Storage bucket.
    pub struct BucketReference {
        required {
            /// Name of the bucket
            bucket_name: String,
            /// Number of the Google Cloud project that holds it
            project_number: String,
        }
    }
}

response_struct! {
    /// A bucket set for a region. The optional fields are known once the
    /// region has confirmed the bucket.
    pub struct StorageBucket {
        required {
            /// Name of the bucket
            bucket_name: String,
            /// Number of the Google Cloud project that holds it
            project_number: String,
        }
        optional {
            /// Cloud KMS key that the bucket encrypts with by default
            kms_key_name: String,
            /// Location of the bucket
            location: String,
            /// ID of the project that holds it
            project_id: String,
        }
    }
}

response_struct! {
    /// A bucket that a region no longer uses.
    pub struct RetiredBucket {
        required {
            /// Name of the bucket
            bucket_name: String,
            /// When this entry is removed
            expires_at: Timestamp,
            /// Number of the Google Cloud project that holds it
            project_number: String,
            /// Code of the region
            region: String,
        }
    }
}

response_struct! {
    /// A check that a bucket failed.
    pub struct StorageFailedCheck {
        required {
            /// Which check, such as `label_mismatch`
            check: String,
            /// What failed and what to change
            message: String,
        }
        optional {
            /// Kind of access that the check was about, such as `ingest`
            role: String,
        }
    }
}

response_struct! {
    /// State of the bucket in one region.
    pub struct StorageRegionStatus {
        required {
            /// Where the region stands
            #[serde(rename = "type")]
            state: DataControlState,
        }
        optional {
            /// Bucket that the region applies now. It is the previous one while
            /// a replacement is pending or failed
            effective_bucket: BucketReference,
            /// Checks that failed last time
            failed_checks: Vec<StorageFailedCheck>,
            /// When the state last became active
            validated_at: Timestamp,
        }
    }
}

/// Customer-owned storage of a profile, on Google Cloud.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[non_exhaustive]
pub enum StorageControl {
    /// Off
    Disabled {
        /// Buckets that regions used before
        retired_buckets: Vec<RetiredBucket>,
    },
    /// On, with a bucket for one region or more
    Enabled {
        /// Bucket by region code
        buckets: HashMap<String, StorageBucket>,
        /// Buckets that regions used before
        retired_buckets: Vec<RetiredBucket>,
        /// State by region code
        status: HashMap<String, StorageRegionStatus>,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

response_struct! {
    /// Keys and buckets of a profile for Claude on Google Cloud's Agent
    /// Platform.
    pub struct GoogleDataControls {
        required {
            /// Label value that each of the profile's buckets must have
            bucket_label_value: String,
            /// Encryption keys
            cmek: CmekControl,
            /// Storage buckets
            storage: StorageControl,
            /// When a control or a region's state last changed
            updated_at: Timestamp,
            /// ID of the profile
            user_profile_id: String,
        }
    }
}

/// Turns customer-managed encryption keys on or off.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[non_exhaustive]
pub enum CmekControlUpdate {
    /// Turn it off and remove the key of every region
    Disabled,
    /// Turn it on or change its keys
    Enabled {
        /// ID of the external key by region code. `None` removes a region's
        /// key, and a region left out keeps its key
        #[serde(default, skip_serializing_if = "HashMap::is_empty")]
        external_key_ids: HashMap<String, Option<String>>,
    },
}

/// Turns customer-owned storage on or off.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[non_exhaustive]
pub enum StorageControlUpdate {
    /// Turn it off and remove the bucket of every region
    Disabled,
    /// Turn it on or change its buckets
    Enabled {
        /// Bucket by region code. `None` removes a region's bucket, and a
        /// region left out keeps its bucket
        #[serde(default, skip_serializing_if = "HashMap::is_empty")]
        buckets: HashMap<String, Option<BucketReference>>,
    },
}

request_struct! {
    /// Changes a profile's keys or buckets. Set one control or both.
    pub struct GoogleDataControlsUpdateRequest {
        optional {
            /// Encryption keys
            cmek: CmekControlUpdate,
            /// Storage buckets
            storage: StorageControlUpdate,
        }
    }
}
