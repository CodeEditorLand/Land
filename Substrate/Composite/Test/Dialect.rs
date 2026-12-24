//! # Composite::Test::Dialect: dialect descriptor round-trips and refusals
//!
//! ## Contract
//!
//! - `Dialect::Parse(&<Text>)` MUST reproduce the descriptor and its digest.
//! - `Dialect::Check` MUST refuse a name without a namespace dot, an empty
//!   version or operation list, whitespace and duplicate operations.
//! - `Dialect::Has` MUST answer membership.
//!
//! ## Limits
//!
//! - Covers fixed descriptors only; no registry or store access.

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

//! Schema index: declares the test leaves under `Dialect/`; each leaf owns one
//! test.

#[path = "Dialect/Dialect_Text_Round_Trips.rs"]
pub mod Dialect_Text_Round_Trips;

#[path = "Dialect/Dialect_Check_Refuses_Bad_Descriptors.rs"]
pub mod Dialect_Check_Refuses_Bad_Descriptors;

#[path = "Dialect/Dialect_Has_Names_Its_Operations.rs"]
pub mod Dialect_Has_Names_Its_Operations;

#[path = "Dialect/Dialect_Compatibility_Matches_Generated_Version_Matrix.rs"]
pub mod Dialect_Compatibility_Matches_Generated_Version_Matrix;

#[path = "Dialect/Support.rs"]
pub mod Support;
