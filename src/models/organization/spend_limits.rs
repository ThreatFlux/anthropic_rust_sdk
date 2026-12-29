//! Spend limits.

use crate::api::resource::page_params;
use crate::models::macros::{open_string_enum, request_struct, response_struct};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

response_struct! {
    /// A user with a spend limit.
    pub struct SpendLimitUser {
        required {
            /// Whether the account is gone or no longer a member
            deleted: bool,
            /// ID of the user
            user_id: String,
        }
        optional {
            /// Email address. `None` without a verified one
            email_address: String,
            /// Name
            name: String,
        }
    }
}

/// Who a spend limit or a request is about.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum SpendLimitActor {
    /// A person
    #[serde(rename = "user_actor")]
    UserActor(SpendLimitUser),
    /// An API key with a limited scope
    #[serde(rename = "scoped_api_key_actor")]
    ScopedApiKeyActor {
        /// ID of the API key
        scoped_api_key_id: String,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

/// What applies after an automatic raise.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum SpendLimitAutoRaiseRevertsTo {
    /// An amount
    #[serde(rename = "amount")]
    Amount {
        /// Amount in cents, after discounts, as a decimal string
        amount: String,
    },
    /// The limit of a broader level
    #[serde(rename = "inherited")]
    Inherited,
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

response_struct! {
    /// A raise that was approved automatically and will lapse.
    pub struct SpendLimitAutoRaise {
        required {
            /// When it lapses
            expires_at: Timestamp,
            /// What applies after that
            reverts_to: SpendLimitAutoRaiseRevertsTo,
            /// ID of the increase request
            spend_limit_increase_request_id: String,
        }
    }
}

open_string_enum! {
    /// Period that a limit covers.
    pub enum SpendLimitPeriod {
        /// A day
        Daily = "daily",
        /// A month
        Monthly = "monthly",
        /// A week
        Weekly = "weekly",
    }
}

/// What a spend limit covers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum SpendLimitScope {
    /// A member
    #[serde(rename = "user")]
    User {
        /// ID of the user
        user_id: String,
    },
    /// A seat tier
    #[serde(rename = "seat_tier")]
    SeatTier {
        /// Seat tier
        seat_tier: String,
    },
    /// An RBAC group
    #[serde(rename = "rbac_group")]
    RbacGroup {
        /// ID of the RBAC group
        rbac_group_id: String,
    },
    /// A service that the organization runs
    #[serde(rename = "organization_service")]
    OrganizationService {
        /// Which of Anthropic's processes did it
        service: String,
    },
    /// The organization
    #[serde(rename = "organization")]
    Organization,
    /// The workspace
    #[serde(rename = "workspace")]
    Workspace {
        /// ID of the workspace
        workspace_id: String,
    },
    /// A usage tier
    #[serde(rename = "usage_tier")]
    UsageTier,
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

response_struct! {
    /// A member's limit in effect and what they have spent.
    pub struct SpendSummary {
        required {
            /// Who it is about
            actor: SpendLimitActor,
            /// Currency of the amounts
            currency: String,
            /// Period that the limit covers
            period: SpendLimitPeriod,
            /// Spent so far in the period, in cents
            period_to_date_spend: String,
            /// What the limit in effect covers
            scope: SpendLimitScope,
            /// Which limit is in effect
            source: SpendLimitScope,
            /// ID of the spend limit
            spend_limit_id: String,
        }
        optional {
            /// The limit in cents, as a decimal string. `None` means no limit
            amount: String,
            /// A raise that was approved automatically and will lapse
            auto_raise: SpendLimitAutoRaise,
        }
    }
}

/// How a request was decided.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum SpendLimitIncreaseRequestResolution {
    /// Decided by a person
    #[serde(rename = "decision")]
    Decision,
    /// Approved automatically
    #[serde(rename = "auto_approval")]
    AutoApproval {
        /// Amount in cents, after discounts, as a decimal string
        amount: String,
        /// Currency of the amounts
        currency: String,
        /// How much was added, in cents
        increase_amount: String,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

open_string_enum! {
    /// Status of a request for a higher limit.
    pub enum SpendLimitIncreaseRequestStatus {
        /// Approved
        Approved = "approved",
        /// Denied
        Denied = "denied",
        /// Not finished yet
        Pending = "pending",
    }
}

response_struct! {
    /// A member's request for a higher limit.
    pub struct SpendLimitIncreaseRequest {
        required {
            /// ID
            id: String,
            /// Who it is about
            actor: SpendLimitActor,
            /// When it was created
            created_at: Timestamp,
            /// Period that the limit covers
            period: SpendLimitPeriod,
            /// Status
            status: SpendLimitIncreaseRequestStatus,
        }
        optional {
            /// How the request was decided
            resolution: SpendLimitIncreaseRequestResolution,
            /// When it was decided
            resolved_at: Timestamp,
            /// Who decided
            resolved_by: SpendLimitActor,
            /// The member's limit and spend
            spend_summary: SpendSummary,
        }
    }
}

response_struct! {
    /// The most that can be spent in a period.
    pub struct SpendLimit {
        required {
            /// ID
            id: String,
            /// When it was created
            created_at: Timestamp,
            /// Currency of the amounts
            currency: String,
            /// Whether extra usage is on
            is_enabled: bool,
            /// Period that the limit covers
            period: SpendLimitPeriod,
            /// What the limit covers
            scope: SpendLimitScope,
            /// When it was last changed
            updated_at: Timestamp,
        }
        optional {
            /// The limit in cents, as a decimal string. `None` means no limit
            amount: String,
            /// A raise that was approved automatically and will lapse
            auto_raise: SpendLimitAutoRaise,
        }
    }
}

response_struct! {
    /// A request that was approved, with the limit it set.
    pub struct ApprovedSpendLimitIncrease {
        required {
            /// ID
            id: String,
            /// Who it is about
            actor: SpendLimitActor,
            /// When it was created
            created_at: Timestamp,
            /// Period that the limit covers
            period: SpendLimitPeriod,
            /// Status
            status: SpendLimitIncreaseRequestStatus,
        }
        optional {
            /// How the request was decided
            resolution: SpendLimitIncreaseRequestResolution,
            /// When it was decided
            resolved_at: Timestamp,
            /// Who decided
            resolved_by: SpendLimitActor,
            /// The limit that was set
            spend_limit: SpendLimit,
            /// The member's limit and spend
            spend_summary: SpendSummary,
        }
    }
}

response_struct! {
    /// Confirms that a spend limit was deleted.
    pub struct DeletedSpendLimit {
        required {
            /// ID
            id: String,
            /// ID of the spend limit
            spend_limit_id: String,
        }
    }
}

open_string_enum! {
    /// Kind of spend limit to list.
    pub enum SpendLimitScopeKind {
        /// The organization
        Organization = "organization",
        /// A service that the organization runs
        OrganizationService = "organization_service",
        /// An RBAC group
        RbacGroup = "rbac_group",
        /// A seat tier
        SeatTier = "seat_tier",
        /// A usage tier
        UsageTier = "usage_tier",
        /// A member
        User = "user",
        /// The workspace
        Workspace = "workspace",
    }
}

/// What a new spend limit covers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum SpendLimitScopeParams {
    /// A member
    #[serde(rename = "user")]
    User {
        /// ID of the user
        user_id: String,
    },
    /// The organization
    #[serde(rename = "organization")]
    Organization,
    /// The workspace
    #[serde(rename = "workspace")]
    Workspace {
        /// ID of the workspace
        workspace_id: String,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

request_struct! {
    /// Filters and paging for a list of effective spend limits.
    pub struct EffectiveSpendLimitListParams {
        optional {
            /// Page size
            limit: u32,
            /// Token from the previous page's `next_page`
            page: String,
            /// Period that the limit covers
            period: Vec<SpendLimitPeriod>,
            /// Only these users
            user_ids: Vec<String>,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of spend limit increase requests.
    pub struct SpendLimitIncreaseRequestListParams {
        optional {
            /// Only these actors
            actor_ids: Vec<String>,
            /// Page size
            limit: u32,
            /// Token from the previous page's `next_page`
            page: String,
            /// Only these statuses
            status: Vec<SpendLimitIncreaseRequestStatus>,
        }
    }
}

request_struct! {
    /// The new limit to approve.
    pub struct SpendLimitIncreaseRequestApproveRequest {
        required {
            /// The new limit in cents, as a decimal string
            amount: String,
        }
        optional {
            /// Period that the limit covers
            period: SpendLimitPeriod,
            /// Whether to leave out the email to the member
            suppress_notification: bool,
        }
    }
}

request_struct! {
    /// How to deny a request.
    pub struct SpendLimitIncreaseRequestDenyRequest {
        optional {
            /// Whether to leave out the email to the member
            suppress_notification: bool,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of spend limits.
    pub struct SpendLimitListParams {
        optional {
            /// Page size
            limit: u32,
            /// Token from the previous page's `next_page`
            page: String,
            /// Only limits of these kinds
            scope_type: Vec<SpendLimitScopeKind>,
            /// Only the limits of this workspace
            workspace_id: String,
        }
    }
}

request_struct! {
    /// A spend limit to set.
    pub struct SpendLimitSetRequest {
        required {
            /// The limit in cents, as a decimal string
            amount: Option<String>,
            /// What the limit covers
            scope: SpendLimitScopeParams,
        }
        optional {
            /// Period that the limit covers
            period: SpendLimitPeriod,
        }
    }
}

page_params!(EffectiveSpendLimitListParams, SpendLimitIncreaseRequestListParams, SpendLimitListParams; optional EffectiveSpendLimitListParams, SpendLimitIncreaseRequestListParams, SpendLimitListParams);
