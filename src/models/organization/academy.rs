//! Claude Academy.

use crate::api::resource::page_params;
use crate::models::common::SortOrder;
use crate::models::macros::{open_string_enum, request_struct, response_struct};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

response_struct! {
    /// The member who takes a course.
    pub struct AcademyMember {
        required {
            /// ID of the user
            user_id: String,
        }
        optional {
            /// Email address. `None` without a verified one
            email_address: String,
        }
    }
}

/// How far a member got in a course.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum AcademyEnrollmentStatus {
    /// Signed up
    #[serde(rename = "enrolled")]
    Enrolled,
    /// Started
    #[serde(rename = "in_progress")]
    InProgress,
    /// Finished
    #[serde(rename = "completed")]
    Completed {
        /// When the course was completed, if known
        #[serde(default, skip_serializing_if = "Option::is_none")]
        completed_at: Option<Timestamp>,
    },
    /// Given up
    #[serde(rename = "withdrawn")]
    Withdrawn,
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

response_struct! {
    /// A member's enrollment in a course.
    pub struct AcademyEnrollment {
        required {
            /// ID
            id: String,
            /// Who it is about
            actor: AcademyMember,
            /// ID of the course
            course_id: String,
            /// When it was created
            created_at: Timestamp,
            /// Status
            status: AcademyEnrollmentStatus,
            /// When it was last changed
            updated_at: Timestamp,
        }
        optional {
            /// When the badge was issued
            badge_issued_at: Timestamp,
            /// Title of the course, while it is on offer
            course_title: String,
        }
    }
}

open_string_enum! {
    /// Time to sort enrollments by.
    pub enum AcademyEnrollmentOrderBy {
        /// `created_at`
        CreatedAt = "created_at",
        /// `updated_at`
        UpdatedAt = "updated_at",
    }
}

request_struct! {
    /// Filters and paging for a list of academy enrollments.
    pub struct AcademyEnrollmentListParams {
        optional {
            /// Page size
            limit: u32,
            /// Sort direction
            order: SortOrder,
            /// What to sort by
            order_by: AcademyEnrollmentOrderBy,
            /// Token from the previous page's `next_page`
            page: String,
            /// Updated after this time
            #[serde(rename = "updated_at[gt]")]
            updated_at_gt: Timestamp,
            /// Updated at or after this time
            #[serde(rename = "updated_at[gte]")]
            updated_at_gte: Timestamp,
            /// Updated before this time
            #[serde(rename = "updated_at[lt]")]
            updated_at_lt: Timestamp,
            /// Updated at or before this time
            #[serde(rename = "updated_at[lte]")]
            updated_at_lte: Timestamp,
        }
    }
}

page_params!(AcademyEnrollmentListParams; optional AcademyEnrollmentListParams);
