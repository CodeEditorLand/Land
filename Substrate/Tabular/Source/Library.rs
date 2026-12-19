//! # Tabular: the record-table substrate
//!
//! ## Contract
//!
//! - `Row::Bytes(<Read>, <Table>) -> Result<Vec<(String, Vec<u8>)>, String>`:
//!   drains a table cursor into owned key and value bytes; an absent table is
//!   an empty vector, never an error.
//! - `Row::Parse(<Rows>, <Fault>) -> Result<Vec<T>, String>`: parses every row
//!   on the rayon pool and MUST preserve the cursor's order.
//! - A borrowed cursor slice MUST NOT cross a worker boundary.
//! - `Select`/`Sort_By` MUST filter by predicate and sort by projected key;
//!   `Filter::Allows` MUST evaluate JSON predicate expressions.
//!
//! ## Limits
//!
//! - Owns table-read mechanics and row select/sort; family declarations, tables
//!   and schemas stay in `Store` until the Tabular decomposition continues.
//! - No I/O, product names or Element imports.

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

#[macro_use]
pub mod Template;

pub mod Address;

pub mod Row;

pub mod Open;

pub mod Table;

pub mod Select;

pub mod Descriptor;

pub mod JSON;

pub mod Filter;
