//! # Connective: retired facade over the composition graph
//!
//! ## Contract
//!
//! - No re-exports here: callers name the owners directly, `Compositional` for
//!   the graph, regime and build vocabulary and `Operational` for `Activation`.
//! - The crate is a documented empty retired facade: no code, no Carrier rows
//!   and no re-exports. Its `Test/` targets are integration tests for the
//!   owning `Compositional` and `Operational` crates (they import the owners
//!   directly and never the facade).
//!
//! ## Limits
//!
//! - No independent implementation here; no store, Element or runtime service.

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
