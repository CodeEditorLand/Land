//! # LibraryStore::Test::S2Query: subtree queries over derived shapes and plane invocations
//!
//! ## Contract
//!
//! - `S2::Address::Query::Shapes_In_Path(<Shapes>, <Parts>)` MUST return the shapes
//!   whose module or declaration prefix matches `<Parts>` and an empty list for
//!   an absent path.
//! - `S2::Address::Query::Cells_In_Path(<At>, <Parts>)` MUST range-scan the store for
//!   the cells inside the path's subtree.
//! - `S2::Address::Query::Invocations_In`, `Sequences_In` and `Flows_In` MUST return the
//!   rows whose sequence cell matches the given cell.
//! - Refuses a store read failure through `Result` from `Cells_In_Path` and a
//!   path that cannot be mapped through the shape/cell queries' `Result`.
//!
//! ## Limits
//!
//! - Uses synthetic schemas/surfaces and one scratch store; only the listed
//!   module and declaration paths are covered.
//! - Refusal cases for invalid paths are exercised in `S2Cell`, not here.
//! - Return ordering is asserted only for the small fixtures, not as a general
//!   guarantee.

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

#[path = "S2Query/Shapes_In_Path_Selects_A_Module_And_A_Declaration.rs"]
pub mod Shapes_In_Path_Selects_A_Module_And_A_Declaration;

#[path = "S2Query/Cells_In_Path_Reads_A_Subtree_By_Range_Scan.rs"]
pub mod Cells_In_Path_Reads_A_Subtree_By_Range_Scan;

#[path = "S2Query/Invocations_In_Follows_Their_Sequence_Cell.rs"]
pub mod Invocations_In_Follows_Their_Sequence_Cell;
