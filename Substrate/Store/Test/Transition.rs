//! # LibraryStore::Test::Transition: transition candidates, matching and digest
//!
//! ## Contract
//!
//! - `Transition::Derive::Candidates(<Store>, <Family>)` MUST derive one row
//!   per member of the named state family for every event in the family's
//!   module, with `To: "Any"` and `Guard` equal to the event name.
//! - An unknown family MUST be refused naming it; a family whose module has no
//!   events MUST yield an empty list (mechanism: `Result`).
//! - `Transition::Next(<Rows>, <Surface>, <From>, <Event>)` MUST match the
//!   surface or `*`, the source kind and the event, and return `None` when no
//!   edge matches.
//! - `Transition::Digest_For(<Row>)` MUST seal the id, surface, endpoints,
//!   event and guard.
//!
//! ## Limits
//!
//! - Scratch store only; the provider state machine gate is covered by
//!   `Check::Run::Fn`, not here.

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

#[path = "Transition/candidates_derive_one_row_per_member_for_module_events.rs"]
pub mod candidates_derive_one_row_per_member_for_module_events;

#[path = "Transition/candidates_yield_nothing_for_a_family_without_events.rs"]
pub mod candidates_yield_nothing_for_a_family_without_events;

#[path = "Transition/next_matches_surface_or_wildcard_and_refuses_absent_edges.rs"]
pub mod next_matches_surface_or_wildcard_and_refuses_absent_edges;
