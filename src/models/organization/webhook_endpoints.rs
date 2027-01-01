//! Webhook endpoints.

use crate::models::common::SortOrder;
use crate::models::macros::{open_string_enum, request_struct, response_struct};
use crate::models::secret::SecretString;
use jiff::Timestamp;

open_string_enum! {
    /// An event that can be delivered.
    pub enum WebhookEndpointEvent {
        /// `external_key.failed`
        ExternalKeyFailed = "external_key.failed",
        /// `external_key.recovered`
        ExternalKeyRecovered = "external_key.recovered",
        /// `external_storage.failed`
        ExternalStorageFailed = "external_storage.failed",
        /// `external_storage.recovered`
        ExternalStorageRecovered = "external_storage.recovered",
        /// `user_profile.enforcement_action_opened`
        UserProfileEnforcementActionOpened = "user_profile.enforcement_action_opened",
        /// `user_profile.enforcement_action_resolved`
        UserProfileEnforcementActionResolved = "user_profile.enforcement_action_resolved",
        /// `user_profile.program_status_updated`
        UserProfileProgramStatusUpdated = "user_profile.program_status_updated",
    }
}

open_string_enum! {
    /// Whether an endpoint is switched on.
    pub enum WebhookEndpointState {
        /// Switched off
        Disabled = "disabled",
        /// Switched on
        Enabled = "enabled",
    }
}

response_struct! {
    /// A new webhook endpoint, with its signing secret.
    pub struct NewWebhookEndpoint {
        required {
            /// ID
            id: String,
            /// When it was created
            created_at: Timestamp,
            /// Description
            description: String,
            /// Why Anthropic disabled the endpoint. Empty otherwise
            disabled_reason: String,
            /// Events to deliver
            enabled_events: Vec<WebhookEndpointEvent>,
            /// Name
            name: String,
            /// Secret that deliveries are signed with. It is returned only once
            signing_secret: SecretString,
            /// Current state
            state: WebhookEndpointState,
            /// When it was last changed
            updated_at: Timestamp,
            /// URL
            url: String,
        }
    }
}

response_struct! {
    /// A URL that events are delivered to.
    pub struct WebhookEndpoint {
        required {
            /// ID
            id: String,
            /// When it was created
            created_at: Timestamp,
            /// Description
            description: String,
            /// Why Anthropic disabled the endpoint. Empty otherwise
            disabled_reason: String,
            /// Events to deliver
            enabled_events: Vec<WebhookEndpointEvent>,
            /// Name
            name: String,
            /// Current state
            state: WebhookEndpointState,
            /// When it was last changed
            updated_at: Timestamp,
            /// URL
            url: String,
        }
    }
}

response_struct! {
    /// Confirms that a webhook endpoint was deleted.
    pub struct DeletedWebhookEndpoint {
        required {
            /// ID
            id: String,
            /// ID of the webhook endpoint
            webhook_endpoint_id: String,
        }
    }
}

response_struct! {
    /// A new signing secret.
    pub struct WebhookSigningSecret {
        required {
            /// Secret that deliveries are signed with. It is returned only once
            signing_secret: SecretString,
        }
    }
}

request_struct! {
    /// Settings for a new webhook endpoint.
    pub struct WebhookEndpointCreateRequest {
        required {
            /// Events to deliver
            enabled_events: Vec<WebhookEndpointEvent>,
            /// URL
            url: String,
        }
        optional {
            /// Description
            description: String,
            /// Name
            name: String,
        }
    }
}

request_struct! {
    /// Changes to a webhook endpoint. Fields left out keep their value.
    pub struct WebhookEndpointUpdateRequest {
        optional {
            /// Description
            description: String,
            /// Events to deliver
            enabled_events: Vec<WebhookEndpointEvent>,
            /// Name
            name: String,
            /// Current state
            state: WebhookEndpointState,
            /// URL
            url: String,
        }
    }
}

request_struct! {
    /// Filters and paging for a list of webhook endpoints.
    pub struct WebhookEndpointListParams {
        optional {
            /// Continue after this ID
            after_id: String,
            /// Continue before this ID
            before_id: String,
            /// Page size
            limit: u32,
            /// Sort direction
            order: SortOrder,
        }
    }
}
