//! # LibraryStore::Test::Query: the query graph memoises and invalidates
//!
//! ## Contract
//!
//! - A tracked query over an unchanged capture MUST run once; calling it again
//!   with the same input MUST NOT increment the run counter.
//! - Changing the capture input MUST invalidate the query and run it again.
//! - `Artefact::All(<Database>, <Input>)` MUST return artefacts in key order,
//!   and `Artefact::One` MUST find a single element/kind or return `None`.
//! - `Cfg::Fn(<Database>, <Input>)` MUST equal `Emit::Cfg_Flags_From(&[], &[])`
//!   for an empty capture.
//!
//! ## Limits
//!
//! - Memoisation is observed through one `AtomicUsize` counter in a
//!   single-threaded test; concurrent queries are not covered.
//! - The `Cfg` agreement is checked only for empty inputs.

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

#[path = "Query/Support.rs"]
mod Support;

#[path = "Query/a_second_question_over_the_same_capture_does_not_run_again.rs"]
pub mod a_second_question_over_the_same_capture_does_not_run_again;

#[path = "Query/artefact_answers_are_key_ordered_and_one_finds_by_element_and_kind.rs"]
pub mod artefact_answers_are_key_ordered_and_one_finds_by_element_and_kind;

#[path = "Query/cfg_query_agrees_with_the_one_implementation.rs"]
pub mod cfg_query_agrees_with_the_one_implementation;
