//! # LibraryStore::Test::S2Stores: validation, cell-key checks and store round-trip for the S2 families
//!
//! ## Contract
//!
//! - The default rows of `S2Shape`, `S2Invocation`, `S2Sequence`, `S2Flow` and
//!   `S2Link` MUST each pass their `Validate`.
//! - `S2::Family::Shape::Validate` MUST refuse an unknown kind, an invalid
//!   `Region` cell, an invalid `Path` cell or a stale digest (mechanism:
//!   `Result`).
//! - `S2::Family::Invocation::Validate` MUST refuse an empty `Shape`;
//!   `S2::Family::Sequence::Validate` an invalid path cell;
//!   `S2::Family::Flow::Validate` an empty `Element`;
//!   `S2::Family::Link::Validate` an unknown kind or stale digest (mechanism:
//!   `Result`).
//! - `Write`/`Read` for each of the five families MUST round-trip the defaults.
//!
//! ## Limits
//!
//! - Only defaults and single-field mutations are exercised; cross-family
//!   references are checked in `S2Gate`, not here.
//! - One row per family is round-tripped.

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

#[path = "S2Stores/The_Default_S2_Rows_Validate.rs"]
pub mod The_Default_S2_Rows_Validate;

#[path = "S2Stores/S2Shape_Refuses_Bad_Kind_Cell_And_Digest.rs"]
pub mod S2Shape_Refuses_Bad_Kind_Cell_And_Digest;

#[path = "S2Stores/S2Invocation_Sequence_Flow_Link_Refuse_Bad_Rows.rs"]
pub mod S2Invocation_Sequence_Flow_Link_Refuse_Bad_Rows;

#[path = "S2Stores/The_S2_Families_Round_Trip_Through_The_Store.rs"]
pub mod The_S2_Families_Round_Trip_Through_The_Store;
