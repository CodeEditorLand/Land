//! # Composite::Test::Atlas: nested nodes, cycles and round-trips
//!
//! ## Contract
//!
//! - `Atlas::New` MUST accept a valid parented tree, sort nodes by id and
//!   produce a deterministic digest.
//! - `Atlas::New` MUST refuse duplicate ids, missing parents, self-parents,
//!   parent cycles and duplicate attribute keys.
//! - `Text`/`Parse` MUST round-trip; `Find`, `Children` and `Depth` MUST read
//!   the tree.
//!
//! ## Limits
//!
//! - Fixed fixture only; no filesystem walk or parser.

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

//! Schema index: declares the test leaves under `Atlas/`; each leaf owns one
//! test.

#[path = "Atlas/Atlas_Builds_Children_And_Depths.rs"]
pub mod Atlas_Builds_Children_And_Depths;

#[path = "Atlas/Atlas_Text_Round_Trips.rs"]
pub mod Atlas_Text_Round_Trips;

#[path = "Atlas/Atlas_Refuses_Bad_Trees.rs"]
pub mod Atlas_Refuses_Bad_Trees;

#[path = "Atlas/Atlas_Is_Deterministic.rs"]
pub mod Atlas_Is_Deterministic;

#[path = "Atlas/Support.rs"]
pub mod Support;
