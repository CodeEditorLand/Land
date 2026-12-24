//! # Syntactic::Test::Summary: summary shape, counts and serialization
//!
//! ## Contract
//!
//! - `Summary::Type::Struct::New` MUST keep language, items, imports and bytes.
//! - `Count(<Kind>)` MUST count only items of that kind in source order.
//! - The summary MUST round-trip through JSON (serde).
//!
//! ## Limits
//!
//! - Does not parse source; parser behavior is covered by `Test::Library`.
//! - Order is asserted only as stored; no canonical sorting is promised.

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

//! Schema index: declares the test leaves under `Summary/`; each leaf owns one
//! test.
#[path = "Summary/new_keeps_language_items_imports_and_bytes.rs"]
pub mod new_keeps_language_items_imports_and_bytes;

#[path = "Summary/count_counts_only_the_requested_kind.rs"]
pub mod count_counts_only_the_requested_kind;

#[path = "Summary/summary_round_trips_through_json.rs"]
pub mod summary_round_trips_through_json;
