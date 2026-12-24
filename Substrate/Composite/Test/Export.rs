//! # Composite::Test::Export: export declaration round-trips and refusals
//!
//! ## Contract
//!
//! - `Export::Parse(&<Text>)` MUST reproduce the declaration and its digest.
//! - `Export::Check` MUST refuse an empty field, an id outside its owner
//!   namespace, a dialect without a namespace dot and a duplicate list entry.
//!
//! ## Limits
//!
//! - Covers fixed declarations only; no registry, store, filesystem or network
//!   access.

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

//! Schema index: declares the test leaves under `Export/`; each leaf owns one
//! test.

#[path = "Export/Export_Text_Round_Trips.rs"]
pub mod Export_Text_Round_Trips;

#[path = "Export/Export_Check_Refuses_Bad_Declarations.rs"]
pub mod Export_Check_Refuses_Bad_Declarations;

#[path = "Export/Support.rs"]
pub mod Support;
