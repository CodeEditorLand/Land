//! # LibraryStore::Test::Filter: row-level filters name their table and evaluate a row
//!
//! ## Contract
//!
//! - `Filter::Permits(<At>, <Table>, <Row>)` MUST allow a row only when every
//!   filter on `<Table>` accepts it; a table with no filters MUST allow every
//!   row.
//! - `Filter::Allows(<Expr>, <Row>)` MUST evaluate `=` and `!=` comparisons and
//!   MUST return `false` for a malformed expression (mechanism: `bool`).
//! - Refuses a lookup when the filter table cannot be read (mechanism: `Result`
//!   from `Filter::Permits`).
//!
//! ## Limits
//!
//! - Only `sender=alice && draft!=true` and three malformed shapes are covered;
//!   other operators and escaping are not tested.
//! - `Allows` reports refusal as `false` without naming the syntax error.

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

#[path = "Filter/a_filter_allows_only_matching_rows.rs"]
pub mod a_filter_allows_only_matching_rows;

#[path = "Filter/a_malformed_expression_refuses_the_row.rs"]
pub mod a_malformed_expression_refuses_the_row;
