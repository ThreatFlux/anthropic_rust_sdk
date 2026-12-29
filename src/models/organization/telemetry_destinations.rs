//! Where telemetry is sent.

use crate::api::resource::page_params;
use crate::models::macros::{open_string_enum, request_struct, response_struct};
use crate::models::secret::SecretString;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

response_struct! {
    /// How deliveries of one signal have gone.
    pub struct TelemetryDeliveryHealth {
        optional {
            /// Last failure
            last_error: String,
            /// When the last failure was
            last_error_at: Timestamp,
            /// When the last delivery succeeded
            last_success_at: Timestamp,
        }
    }
}

response_struct! {
    /// How deliveries to a destination have gone.
    pub struct TelemetryDestinationHealth {
        required {
            /// Traces
            traces: TelemetryDeliveryHealth,
        }
    }
}

/// Why a destination is switched off.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum TelemetryDestinationDisabledReason {
    /// Switched off through the API
    #[serde(rename = "caller")]
    Caller,
    /// Deliveries kept failing
    #[serde(rename = "sustained_failure")]
    SustainedFailure,
    /// The address cannot be reached
    #[serde(rename = "invalid_address")]
    InvalidAddress,
    /// The endpoint redirects
    #[serde(rename = "redirect")]
    Redirect,
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

/// Whether a destination is switched on.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum TelemetryDestinationState {
    /// Switched on
    #[serde(rename = "enabled")]
    Enabled,
    /// Switched off
    #[serde(rename = "disabled")]
    Disabled {
        /// Reason
        reason: TelemetryDestinationDisabledReason,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

open_string_enum! {
    /// Whether traces hold content.
    pub enum TelemetryDestinationContentMode {
        /// Metadata only
        MetadataOnly = "metadata_only",
        /// Prompts, replies and tool content too
        Content = "content",
    }
}

request_struct! {
    /// How traces are sent.
    pub struct TelemetryDestinationTraces {
        optional {
            /// Whether traces hold content or only metadata
            content_mode: TelemetryDestinationContentMode,
            /// Whether it is switched on
            enabled: bool,
            /// URL to send to
            endpoint_url: String,
            /// Most bytes of content in one span
            max_content_bytes: i64,
        }
    }
}

/// Which workspaces a destination covers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum TelemetryDestinationWorkspaces {
    /// Every workspace
    #[serde(rename = "all")]
    All,
    /// Only the listed workspaces
    #[serde(rename = "include")]
    Include {
        /// IDs of the workspaces
        #[serde(default, skip_serializing_if = "Option::is_none")]
        workspace_ids: Option<Vec<String>>,
    },
    /// All but the listed workspaces
    #[serde(rename = "exclude")]
    Exclude {
        /// IDs of the workspaces
        #[serde(default, skip_serializing_if = "Option::is_none")]
        workspace_ids: Option<Vec<String>>,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

response_struct! {
    /// A place that telemetry is sent to.
    pub struct TelemetryDestination {
        required {
            /// ID
            id: String,
            /// When it was created
            created_at: Timestamp,
            /// How deliveries have gone
            delivery_health: TelemetryDestinationHealth,
            /// URL to send to
            endpoint_url: String,
            /// Names of the extra headers. Values are never returned
            header_names: Vec<String>,
            /// Current state
            state: TelemetryDestinationState,
            /// Traces
            traces: TelemetryDestinationTraces,
            /// When it was last changed
            updated_at: Timestamp,
            /// Which workspaces are covered
            workspaces: TelemetryDestinationWorkspaces,
        }
        optional {
            /// Name shown to people
            display_name: String,
        }
    }
}

response_struct! {
    /// Confirms that a telemetry destination was deleted.
    pub struct DeletedTelemetryDestination {
        required {
            /// ID of the telemetry destination
            telemetry_destination_id: String,
        }
    }
}

/// Whether a test delivery worked.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum TelemetryDestinationTestOutcome {
    /// It worked
    #[serde(rename = "success")]
    Success,
    /// It failed
    #[serde(rename = "failure")]
    Failure {
        /// What went wrong
        error: String,
    },
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

response_struct! {
    /// Result of a test delivery.
    pub struct TelemetryDestinationTest {
        required {
            /// Outcome
            result: TelemetryDestinationTestOutcome,
        }
    }
}

response_struct! {
    /// A workspace on a destination's list.
    pub struct TelemetryDestinationWorkspace {
        required {
            /// When it was created
            created_at: Timestamp,
            /// ID of the telemetry destination
            telemetry_destination_id: String,
            /// ID of the workspace
            workspace_id: String,
        }
    }
}

response_struct! {
    /// Confirms that a telemetry destination workspace was deleted.
    pub struct DeletedTelemetryDestinationWorkspace {
        required {
            /// ID of the telemetry destination
            telemetry_destination_id: String,
            /// ID of the workspace
            workspace_id: String,
        }
    }
}

/// Whether to switch a destination on.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum TelemetryDestinationStateParams {
    /// Switched on
    #[serde(rename = "enabled")]
    Enabled,
    /// Switched off
    #[serde(rename = "disabled")]
    Disabled,
    /// A kind this SDK does not know, kept as received
    #[serde(untagged)]
    Unknown(Value),
}

request_struct! {
    /// Settings for a new telemetry destination.
    pub struct TelemetryDestinationCreateRequest {
        required {
            /// URL to send to
            endpoint_url: String,
            /// Which workspaces are covered
            workspaces: TelemetryDestinationWorkspaces,
        }
        optional {
            /// Name shown to people
            display_name: String,
            /// Headers to send with requests
            headers: HashMap<String, SecretString>,
            /// Traces
            traces: TelemetryDestinationTraces,
        }
    }
}

request_struct! {
    /// Changes to a telemetry destination. Fields left out keep their value.
    pub struct TelemetryDestinationUpdateRequest {
        optional {
            /// URL to send to
            endpoint_url: String,
            /// Current state
            state: TelemetryDestinationStateParams,
            /// Which workspaces are covered
            workspaces: TelemetryDestinationWorkspaces,
        }
        clearable {
            /// Name shown to people
            display_name: String,
            /// Headers to send with requests
            headers: HashMap<String, Option<SecretString>>,
            /// Traces
            traces: TelemetryDestinationTraces,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of telemetry destinations.
    pub struct TelemetryDestinationListParams {
        optional {
            /// Page size
            limit: u32,
            /// Token from the previous page's `next_page`
            page: String,
            /// Only destinations that list one of these workspaces
            workspace_ids: Vec<String>,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of telemetry destination workspaces.
    pub struct TelemetryDestinationWorkspaceListParams {
        optional {
            /// Page size
            limit: u32,
            /// Token from the previous page's `next_page`
            page: String,
        }
    }
}

page_params!(TelemetryDestinationListParams, TelemetryDestinationWorkspaceListParams; optional TelemetryDestinationListParams, TelemetryDestinationWorkspaceListParams);
