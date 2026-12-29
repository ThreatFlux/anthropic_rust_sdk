//! Compliance review: messages that Anthropic flagged for an organization to
//! review.

use crate::api::resource::page_params;
use crate::models::common::SortOrder;
use crate::models::macros::{open_string_enum, request_struct, response_struct};
use crate::models::message::MessageResponse;
use crate::types::TokenPage;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

open_string_enum! {
    /// Why messages were flagged.
    pub enum PolicyCategory {
        /// Cyber harm
        Cyber = "cyber",
        /// Biological harm
        Bio = "bio",
        /// Chemical harm
        Chem = "chem",
        /// Radiological or nuclear harm
        Radnuc = "radnuc",
        /// The API's `cgw` category
        Cgw = "cgw",
        /// The API's `mgw` category
        Mgw = "mgw",
        /// The API's `io` category
        Io = "io",
        /// Fraud
        Fraud = "fraud",
        /// Violent extremism
        ViolentExtremism = "violent_extremism",
        /// Surveillance
        Surveillance = "surveillance",
        /// Human exploitation
        HumanExploitation = "human_exploitation",
        /// Self-harm
        SelfHarm = "self_harm",
        /// Adult content
        AdultContent = "adult_content",
        /// Extraction of the model's reasoning
        ReasoningExtraction = "reasoning_extraction",
        /// The API's `frontier_llm` category
        FrontierLlm = "frontier_llm",
        /// A compromised key
        CompromisedKey = "compromised_key",
        /// Harmless. Not for a response to a case
        Benign = "benign",
        /// Something else
        Other = "other",
        /// Not determined. Not for a response to a case
        Undetermined = "undetermined",
    }
}

/// What Anthropic did before it sent a case.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[non_exhaustive]
pub enum ReviewEnforcementAction {
    /// One message or more ended in a refusal
    Refusal,
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

open_string_enum! {
    /// How a case came to be closed.
    pub enum ReviewCaseCloseKind {
        /// The organization responded
        Responded = "responded",
        /// The time to respond ran out
        WindowEnded = "window_ended",
        /// Anthropic closed it
        EndedByAnthropic = "ended_by_anthropic",
    }
}

response_struct! {
    /// Why a case was closed.
    pub struct ReviewCaseCloseReason {
        required {
            /// How it came to be closed
            #[serde(rename = "type")]
            kind: ReviewCaseCloseKind,
        }
    }
}

/// Whether Anthropic waits for a response to a case.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[non_exhaustive]
pub enum ReviewCaseStatus {
    /// Waiting for a response
    Open,
    /// Closed for good
    Closed {
        /// Why it was closed
        reason: ReviewCaseCloseReason,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

response_struct! {
    /// A flagged message of a case.
    pub struct ReviewTranscript {
        required {
            /// ID to read the message with
            item_id: String,
        }
        optional {
            /// User profile that the message belongs to
            user_profile_id: String,
        }
    }
}

response_struct! {
    /// Flagged messages for the organization to review.
    pub struct ReviewCase {
        required {
            /// ID
            id: String,
            /// When Anthropic sent the case. The time to respond starts here
            created_at: Timestamp,
            /// UUID of the organization that sent the messages
            organization_id: String,
            /// Why the messages were flagged
            policy_categories: Vec<PolicyCategory>,
            /// Whether Anthropic waits for a response
            status: ReviewCaseStatus,
            /// The flagged messages
            transcripts: Vec<ReviewTranscript>,
            /// When the case last changed
            updated_at: Timestamp,
        }
        optional {
            /// What Anthropic did before it sent the case
            enforcement_action: ReviewEnforcementAction,
            /// Workspace that sent the messages
            workspace_id: String,
        }
    }
}

open_string_enum! {
    /// Conclusion of a review.
    pub enum ReviewDetermination {
        /// A policy was violated
        Violation = "violation",
        /// No policy was violated
        NoViolation = "no_violation",
    }
}

request_struct! {
    /// Conclusion on one message of a case.
    pub struct ReviewVerdict {
        required {
            /// Conclusion on the message
            determination: ReviewDetermination,
            /// ID of the message
            item_id: String,
        }
        optional {
            /// Policy that the message violated
            policy_category: PolicyCategory,
        }
    }
}

request_struct! {
    /// Responds to a case, which closes it for good.
    pub struct ReviewCaseRespondRequest {
        required {
            /// Conclusion on the case as a whole
            determination: ReviewDetermination,
        }
        optional {
            /// Policies that were violated: one to four with a violation, none
            /// without
            policy_categories: Vec<PolicyCategory>,
            /// Conclusions on single messages
            verdicts: Vec<ReviewVerdict>,
        }
    }
}

open_string_enum! {
    /// Which cases to list.
    pub enum ReviewCaseStatusFilter {
        /// Those waiting for a response
        Open = "open",
        /// Those that are closed
        Closed = "closed",
    }
}

open_string_enum! {
    /// What a list of cases is sorted by.
    pub enum ReviewCaseOrderBy {
        /// When Anthropic sent the case
        CreatedAt = "created_at",
        /// When the case last changed
        UpdatedAt = "updated_at",
    }
}

request_struct! {
    /// Filters and paging for a list of cases.
    ///
    /// To keep a copy in step, sort by `updated_at` ascending and pass the
    /// latest `updated_at` read so far as `updated_at_gte`.
    pub struct ReviewCaseListParams {
        optional {
            /// Sent after this time
            #[serde(rename = "created_at[gt]")]
            created_at_gt: Timestamp,
            /// Sent at or after this time
            #[serde(rename = "created_at[gte]")]
            created_at_gte: Timestamp,
            /// Sent before this time
            #[serde(rename = "created_at[lt]")]
            created_at_lt: Timestamp,
            /// Sent at or before this time
            #[serde(rename = "created_at[lte]")]
            created_at_lte: Timestamp,
            /// Page size
            limit: u32,
            /// Sort direction
            order: SortOrder,
            /// What to sort by
            order_by: ReviewCaseOrderBy,
            /// Token from the previous page's `next_page`
            page: String,
            /// Only open or only closed cases
            status: ReviewCaseStatusFilter,
            /// Changed after this time
            #[serde(rename = "updated_at[gt]")]
            updated_at_gt: Timestamp,
            /// Changed at or after this time. Slightly older ones can come too
            #[serde(rename = "updated_at[gte]")]
            updated_at_gte: Timestamp,
            /// Changed before this time
            #[serde(rename = "updated_at[lt]")]
            updated_at_lt: Timestamp,
            /// Changed at or before this time
            #[serde(rename = "updated_at[lte]")]
            updated_at_lte: Timestamp,
            /// Only cases with a message of this user profile
            user_profile_id: String,
        }
    }
}

/// A page of cases. It can be short or empty although more follow.
pub type ReviewCaseListResponse = TokenPage<ReviewCase>;

open_string_enum! {
    /// What a notice is for.
    pub enum ReviewNoticeType {
        /// Asks for a response to the cases that it names
        ResponseRequested = "response_requested",
        /// Warns
        Warning = "warning",
        /// Asks a question
        Question = "question",
    }
}

response_struct! {
    /// Kind of a notice.
    pub struct ReviewNoticeKind {
        required {
            /// What the notice is for
            #[serde(rename = "type")]
            kind: ReviewNoticeType,
        }
    }
}

response_struct! {
    /// A notice from Anthropic about cases or the whole organization.
    pub struct ReviewNotice {
        required {
            /// ID
            id: String,
            /// Cases that it is about. Empty for the whole organization
            case_ids: Vec<String>,
            /// When Anthropic sent it
            created_at: Timestamp,
            /// What it is for
            kind: ReviewNoticeKind,
            /// Its text
            message: String,
            /// UUID of the organization
            organization_id: String,
        }
        optional {
            /// When Anthropic asks for an answer by
            respond_by: Timestamp,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of notices.
    pub struct ReviewNoticeListParams {
        optional {
            /// Only notices about this case
            case_id: String,
            /// Sent after this time
            #[serde(rename = "created_at[gt]")]
            created_at_gt: Timestamp,
            /// Sent at or after this time. Slightly older ones can come too
            #[serde(rename = "created_at[gte]")]
            created_at_gte: Timestamp,
            /// Sent before this time
            #[serde(rename = "created_at[lt]")]
            created_at_lt: Timestamp,
            /// Sent at or before this time
            #[serde(rename = "created_at[lte]")]
            created_at_lte: Timestamp,
            /// Page size
            limit: u32,
            /// Sort direction
            order: SortOrder,
            /// Token from the previous page's `next_page`
            page: String,
        }
    }
}

/// A page of notices.
pub type ReviewNoticeListResponse = TokenPage<ReviewNotice>;

page_params!(
    ReviewCaseListParams, ReviewNoticeListParams;
    optional ReviewCaseListParams, ReviewNoticeListParams
);

/// Who sent a message.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[non_exhaustive]
pub enum ReviewActor {
    /// A user
    UserActor {
        /// ID of the user
        user_id: String,
        /// Email address, if it is known
        #[serde(default, skip_serializing_if = "Option::is_none")]
        email_address: Option<String>,
    },
    /// An API key
    ApiActor {
        /// ID of the API key
        api_key_id: String,
    },
    /// A service account
    ServiceAccountActor {
        /// ID of the service account
        service_account_id: String,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

/// Why a message's content is not returned.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[non_exhaustive]
pub enum ContentUnavailableReason {
    /// No copy was stored
    NotCaptured,
    /// The stored copy can't be returned
    StoredCopyUnavailable,
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

/// A stored request and its response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[non_exhaustive]
pub enum ReviewMessageContent {
    /// A call that created a message. Both parts are JSON as received, so that
    /// a review sees all of what was stored
    CreateMessage {
        /// Body of the request, without thinking blocks
        request: Value,
        /// The model's message, without thinking blocks, or `None` when none
        /// was stored
        #[serde(default)]
        response: Option<Value>,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

impl ReviewMessageContent {
    /// The stored response as the type that the Messages API returns, or
    /// `None` when none was stored.
    pub fn message(&self) -> crate::Result<Option<MessageResponse>> {
        match self {
            Self::CreateMessage {
                response: Some(response),
                ..
            } => Ok(Some(serde_json::from_value(response.clone())?)),
            _ => Ok(None),
        }
    }
}

response_struct! {
    /// A message sent to Claude.
    pub struct ReviewMessageDetails {
        optional {
            /// The stored request and response
            content: ReviewMessageContent,
            /// Why `content` is `None`
            content_unavailable_reason: ContentUnavailableReason,
            /// Model that the call named
            model: String,
        }
    }
}

/// What a review item holds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[non_exhaustive]
pub enum ReviewItemDetails {
    /// A message sent to Claude
    Message(ReviewMessageDetails),
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

/// Why a review item can be read.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[non_exhaustive]
pub enum ReviewReadReason {
    /// Anthropic flagged it for the organization to review
    SafeguardsReview,
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

response_struct! {
    /// One stored item that the organization can read for a review.
    pub struct ReviewItem {
        required {
            /// ID. For a message, its own ID
            id: String,
            /// When the item stops being readable at the latest
            content_expires_at: Timestamp,
            /// When Anthropic received the call
            created_at: Timestamp,
            /// What the item holds
            details: ReviewItemDetails,
            /// UUID of the organization
            organization_id: String,
            /// Why the item can be read
            read_reason: ReviewReadReason,
        }
        optional {
            /// Who sent the message
            actor: ReviewActor,
            /// User profile that the item belongs to
            user_profile_id: String,
            /// Workspace that the item belongs to
            workspace_id: String,
        }
    }
}
