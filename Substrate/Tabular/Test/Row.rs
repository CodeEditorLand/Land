//! # Tabular::Test::Row: table reads, ordered parallel parse and row digests
//!
//! ## Contract
//!
//! - `Row::Bytes::Fn(<Read>, <Table>)` MUST drain a table into owned `(key,
//!   bytes)` rows, MUST return an empty vector for an absent table, and MUST
//!   refuse a table that cannot be opened for a reason other than absence
//!   (mechanism: `Result`).
//! - `Row::Parse::Fn(<Rows>, <Fault>)` MUST parse every row and MUST preserve
//!   the input order on both the inline and parallel paths, propagating the
//!   caller's fault text (mechanism: `Result`).
//! - `Row::Digest::Fn(<Rows>, <Key>)` MUST hash canonical `(key, JSON bytes)`
//!   pairs independently of the input order.
//!
//! ## Limits
//!
//! - Uses one temporary store keyed by process id and removes it at the end; a
//!   panic leaves it behind.
//! - Exercises up to 200 rows and one type-mismatch fault; concurrent readers
//!   and corrupt values are not covered.
//!
//! Because: order preservation and absent-table emptiness are the two silent
//! failure modes of the parallel read path.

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

//! Schema index: declares the test leaves under `Row/`; each leaf owns one
//! test.

#[path = "Row/Bytes_Drains_Rows_And_Returns_Empty_For_An_Absent_Table.rs"]
pub mod Bytes_Drains_Rows_And_Returns_Empty_For_An_Absent_Table;

#[path = "Row/Bytes_Refuses_A_Table_Open_Type_Mismatch.rs"]
pub mod Bytes_Refuses_A_Table_Open_Type_Mismatch;

#[path = "Row/Parse_Preserves_Order_On_Inline_And_Parallel_Paths.rs"]
pub mod Parse_Preserves_Order_On_Inline_And_Parallel_Paths;

#[path = "Row/Parse_Propagates_The_Caller_Fault_Text.rs"]
pub mod Parse_Propagates_The_Caller_Fault_Text;

#[path = "Row/Digest_Is_Order_Independent_And_Matches_Canonical_Row_Hash.rs"]
pub mod Digest_Is_Order_Independent_And_Matches_Canonical_Row_Hash;

#[path = "Row/Support.rs"]
pub mod Support;
