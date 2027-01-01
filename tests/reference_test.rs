//! Every typed method against the request and response that the API reference
//! documents for it.
//!
//! `fixtures/reference` holds the examples of
//! <https://platform.claude.com/docs/en/api> as of 2026-12-29.

#[path = "reference_test/admin_core.rs"]
mod admin_core;
#[path = "reference_test/compliance.rs"]
mod compliance;
#[path = "reference_test/harness.rs"]
mod harness;
#[path = "reference_test/managed_agents.rs"]
mod managed_agents;
#[path = "reference_test/organization/mod.rs"]
mod organization;
#[path = "reference_test/research.rs"]
mod research;
#[path = "reference_test/user_profiles.rs"]
mod user_profiles;
