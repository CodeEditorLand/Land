//! # LibraryStore::Test::S2Policy: policy validation, rail state lookup and the store round-trip
//!
//! ## Contract
//!
//! - `S2::Family::Policy::Defaults()` MUST return three policies, each `On` at
//!   the root cell `1000000000000000`, and each MUST pass
//!   `S2::Family::Policy::Validate`.
//! - `S2::Family::Policy::State_Of(<Rows>, <Rail>)` MUST return `Some(<State>)`
//!   for a declared rail and `None` for an unknown rail.
//! - `S2::Family::Policy::Write(<At>, <Rows>)` and
//!   `S2::Family::Policy::Read(<At>)` MUST round-trip the default policies.
//! - Refuses a bad cell key, an unknown state or a stale digest (mechanism:
//!   `Result` from `S2::Family::Policy::Validate`).
//!
//! ## Limits
//!
//! - Only the three default policies are validated; custom policy sets and rail
//!   evaluation beyond `State_Of` are not covered.
//! - The test does not assert exact error text, only refusal.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[path = "../Support.rs"]
mod Support;

#[path = "S2Policy/The_Default_Policies_Validate.rs"]
pub mod The_Default_Policies_Validate;

#[path = "S2Policy/State_Of_Finds_A_Rail_Or_Returns_None.rs"]
pub mod State_Of_Finds_A_Rail_Or_Returns_None;

#[path = "S2Policy/Bad_Cell_State_And_Digest_Are_Refused.rs"]
pub mod Bad_Cell_State_And_Digest_Are_Refused;

#[path = "S2Policy/Policies_Round_Trip_Through_The_Store.rs"]
pub mod Policies_Round_Trip_Through_The_Store;
