//! # LibraryStore::Test::RecurseFamily: Proposal and Reading rows round-trip
//!
//! ## Contract
//!
//! - `Proposal::From_Proposal` MUST validate, round-trip through
//!   `Proposal::Write`/`Read`, and refuse a stale digest or unknown status.
//! - `Reading::New` MUST validate, round-trip through `Reading::Write`/`Read`,
//!   and refuse a stale digest or mismatched proposal header.
//!
//! ## Limits
//!
//! - One scratch store and fixed fixtures; no Recurse scan or decision
//!   lifecycle is exercised.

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

mod Support;

#[path = "RecurseFamily/Proposal_Round_Trips_And_Refuses_Bad_Rows.rs"]
pub mod Proposal_Round_Trips_And_Refuses_Bad_Rows;

#[path = "RecurseFamily/Reading_Round_Trips_And_Refuses_Bad_Rows.rs"]
pub mod Reading_Round_Trips_And_Refuses_Bad_Rows;
