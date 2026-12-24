//! # Tabular::Test::Open: one writer, many read-only readers
//!
//! ## Contract
//!
//! - `Open::Access::Write::Fn(<Store>)` MUST create an absent store and reopen
//!   an existing store without truncating its rows, both in `SingleWriter`
//!   mode.
//! - `Open::Access::Read::Fn(<Store>)` MUST open an existing store read-only
//!   and see the rows committed by a writer.
//! - `Open::Access::Read::Fn(<Store>)` MUST refuse an absent store and MUST NOT
//!   create the file (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Uses a temporary file keyed by process id and removes it at the end; a
//!   panic leaves it behind.
//! - Exercises one writer and one reader sequentially; concurrent processes and
//!   corruption cases are not covered.
//!
//! Because: a reader that silently creates an empty store would hide a missing
//! publication, so absent-store refusal is pinned.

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

//! Schema index: declares the test leaves under `Open/`; each leaf owns one
//! test.

#[path = "Open/Write_Creates_An_Absent_Store_And_Reopens_Existing_Rows.rs"]
pub mod Write_Creates_An_Absent_Store_And_Reopens_Existing_Rows;

#[path = "Open/Read_Sees_Committed_Rows.rs"]
pub mod Read_Sees_Committed_Rows;

#[path = "Open/Read_Refuses_An_Absent_Store_Without_Creating_It.rs"]
pub mod Read_Refuses_An_Absent_Store_Without_Creating_It;

#[path = "Open/Support.rs"]
pub mod Support;
