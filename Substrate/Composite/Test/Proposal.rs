//! # Composite::Test::Proposal: proposal values, round-trips and refusals
//!
//! ## Contract
//!
//! - `Proposal::New` MUST sort collections, set a stable digest and pass
//!   `Check`; `Text`/`Parse` MUST round-trip.
//! - `Check` MUST refuse duplicate dialect names, export ids, node ids and
//!   constraints, and empty or delimiter-bearing header fields.
//!
//! ## Limits
//!
//! - Fixed fixtures only; no Atlas diff or filesystem.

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

//! Schema index: declares the test leaves under `Proposal/`; each leaf owns one
//! test.

#[path = "Proposal/Proposal_Text_Round_Trips.rs"]
pub mod Proposal_Text_Round_Trips;

#[path = "Proposal/Proposal_Refuses_Duplicates.rs"]
pub mod Proposal_Refuses_Duplicates;

#[path = "Proposal/Proposal_Refuses_Empty_And_Delimited_Fields.rs"]
pub mod Proposal_Refuses_Empty_And_Delimited_Fields;

#[path = "Proposal/Support.rs"]
pub mod Support;
