//! The IP allowlist.

use crate::models::macros::{open_tagged_enum, request_struct, response_struct};

open_tagged_enum! {
    /// Where admins can reach the settings page from.
    #[derive(Debug, Clone, PartialEq)]
    pub enum IpAllowlistAdminAccess {
        /// From any address
        #[serde(rename = "any_address")]
        AnyAddress,
        /// Only from listed addresses
        #[serde(rename = "listed_addresses_only")]
        ListedAddressesOnly,
    }
}

open_tagged_enum! {
    /// Whether the list is enforced.
    #[derive(Debug, Clone, PartialEq)]
    pub enum IpAllowlistEnforcement {
        /// Switched on
        #[serde(rename = "enabled")]
        Enabled {
            /// Whether admins can reach the settings page from any address
            admin_access: IpAllowlistAdminAccess,
        },
        /// Switched off
        #[serde(rename = "disabled")]
        Disabled,
    }
}

response_struct! {
    /// Addresses that can use the organization.
    pub struct IpAllowlist {
        required {
            /// Whether the list is enforced. It is switched on claude.ai
            enforcement: IpAllowlistEnforcement,
            /// Allowed ranges in CIDR notation
            ip_ranges: Vec<String>,
            /// Version of the list. The update fails when it has changed since
            ip_ranges_version: String,
        }
    }
}

request_struct! {
    /// Changes to an IP allowlist. Fields left out keep their value.
    pub struct IpAllowlistUpdateRequest {
        required {
            /// Allowed ranges in CIDR notation
            ip_ranges: Vec<String>,
            /// Version of the list. The update fails when it has changed since
            ip_ranges_version: String,
        }
    }
}
