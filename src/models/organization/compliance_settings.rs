//! Compliance settings.

use crate::models::macros::{open_string_enum, open_tagged_enum, request_struct, response_struct};

open_tagged_enum! {
    /// Whether the Compliance API is on.
    #[derive(Debug, Clone, PartialEq)]
    pub enum ComplianceApiState {
        /// Switched on
        #[serde(rename = "enabled")]
        Enabled,
        /// Switched off
        #[serde(rename = "disabled")]
        Disabled,
    }
}

open_string_enum! {
    /// Whether Access Transparency is on.
    pub enum AccessTransparencyState {
        /// Switched off
        Disabled = "disabled",
        /// Switched on
        Enabled = "enabled",
    }
}

response_struct! {
    /// State of Access Transparency.
    pub struct AccessTransparency {
        required {
            /// Which kind this is
            #[serde(rename = "type")]
            kind: AccessTransparencyState,
        }
    }
}

response_struct! {
    /// Compliance settings of the organization.
    pub struct ComplianceSettings {
        required {
            /// Current state
            state: ComplianceApiState,
        }
        optional {
            /// Whether Access Transparency is on
            access_transparency: AccessTransparency,
        }
    }
}

request_struct! {
    /// Changes to a compliance settings. Fields left out keep their value.
    pub struct ComplianceSettingsUpdateRequest {
        required {
            /// Current state
            state: ComplianceApiState,
        }
    }
}
