//! Where telemetry is sent.

use crate::api::resource::page_params;
use crate::models::macros::{open_string_enum, open_tagged_enum, request_struct, response_struct};
use crate::models::secret::SecretString;
use jiff::Timestamp;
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

open_tagged_enum! {
    /// Why a destination is switched off.
    #[derive(Debug, Clone, PartialEq)]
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
    }
}

open_tagged_enum! {
    /// Whether a destination is switched on.
    #[derive(Debug, Clone, PartialEq)]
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
    }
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

open_tagged_enum! {
    /// Which workspaces a destination covers.
    #[derive(Debug, Clone, PartialEq)]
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
    }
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

open_tagged_enum! {
    /// Whether a test delivery worked.
    #[derive(Debug, Clone, PartialEq)]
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
    }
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

open_tagged_enum! {
    /// Whether to switch a destination on.
    #[derive(Debug, Clone, PartialEq)]
    pub enum TelemetryDestinationStateParams {
        /// Switched on
        #[serde(rename = "enabled")]
        Enabled,
        /// Switched off
        #[serde(rename = "disabled")]
        Disabled,
    }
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
            /// Headers to change, by name. `None` removes one, and a header left out stays
            /// unless `endpoint_url` has a new host or port. Send `endpoint_url` along with
            /// a new value
            headers: HashMap<String, Option<SecretString>>,
            /// State to switch to
            state: TelemetryDestinationStateParams,
            /// Which workspaces to cover
            workspaces: TelemetryDestinationWorkspaces,
        }
        clearable {
            /// Name shown to people
            display_name: String,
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
            /// Only destinations that cover at least one of these workspaces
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
