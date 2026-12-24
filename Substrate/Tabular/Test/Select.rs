//! # Tabular::Test::Select: predicate filtering and keyed sorting
//!
//! ## Contract
//!
//! - `Select::Select::Fn(<Rows>, <Predicate>, <Key>)` MUST keep only rows the
//!   predicate accepts and return them sorted by the projected key.
//! - `Query::Select::Sort_By::Fn(<Rows>, <Key>)` MUST sort the slice in place
//!   by the projected key.
//! - Sorting MUST not depend on the original row order for distinct keys.
//!
//! ## Limits
//!
//! - Covers small owned vectors of tuples with string keys; tie ordering,
//!   non-string keys and very large inputs are not tested.
//! - Only the relative order of returned rows is asserted, not the sort
//!   algorithm's stability.
//!
//! Because: `Select` is the shared filter-then-sort tail used by every family
//! reader.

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

//! Schema index: declares the test leaves under `Select/`; each leaf owns one
//! test.

#[path = "Select/Select_Filters_Then_Sorts_By_Projected_Key.rs"]
pub mod Select_Filters_Then_Sorts_By_Projected_Key;

#[path = "Select/Select_Ignores_Original_Order_For_Distinct_Keys.rs"]
pub mod Select_Ignores_Original_Order_For_Distinct_Keys;

#[path = "Select/Sort_By_Sorts_In_Place_And_Handles_Empty_Input.rs"]
pub mod Sort_By_Sorts_In_Place_And_Handles_Empty_Input;

#[path = "Select/Select_Returns_Empty_When_Nothing_Matches.rs"]
pub mod Select_Returns_Empty_When_Nothing_Matches;

#[path = "Select/Support.rs"]
pub mod Support;
