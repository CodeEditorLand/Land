//! # LibraryStore::Test::DialectFamily: dialect row validation and round-trip
//!
//! ## Contract
//!
//! - `Dialect::Validate` MUST accept a valid `Composite::Dialect` row whose
//!   digest matches its text form and MUST refuse a stale digest, a name
//!   without a namespace dot, an empty operation list and duplicate operations.
//! - `Dialect::Write`/`Read` MUST round-trip rows and their digests.
//!
//! ## Limits
//!
//! - One scratch store and one descriptor only; no Element or Exchange
//!   resolution is exercised.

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

#[path = "DialectFamily/A_Valid_Dialect_Is_Accepted_And_Round_Trips.rs"]
pub mod A_Valid_Dialect_Is_Accepted_And_Round_Trips;

#[path = "DialectFamily/A_Stale_Digest_Is_Refused.rs"]
pub mod A_Stale_Digest_Is_Refused;

#[path = "DialectFamily/A_Bad_Row_Is_Refused.rs"]
pub mod A_Bad_Row_Is_Refused;
