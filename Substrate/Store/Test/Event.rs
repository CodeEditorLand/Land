//! # LibraryStore::Test::Event: event-table rows are visible in the transaction and gone at commit
//!
//! ## Contract
//!
//! - `Family::Write_Rows(<At>, <Table>, <Definition>, <Rows>, <Key>, <Hook>,
//!   None, false, None, <Event>)` MUST write the rows in the transaction; with
//!   `Event = true` the rows MUST be cleared at commit and with `Event = false`
//!   they MUST persist.
//! - `Family::Read_Rows::<String>(<At>, <Definition>, <Key>)` MUST return the
//!   persisted probe rows.
//! - Refuses the write or read when the store or table cannot be opened
//!   (mechanism: `Result` from `Family::Write_Rows` / `Family::Read_Rows`).
//!
//! ## Limits
//!
//! - Only the `Event_Probe` table with two string keys is exercised; events on
//!   other families are not covered.
//! - The helper passes `None` for the optional hook and failure parameters, so
//!   those paths are untested here.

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

#[path = "Event/an_event_write_leaves_no_rows_behind.rs"]
pub mod an_event_write_leaves_no_rows_behind;

#[path = "Event/a_plain_write_keeps_its_rows.rs"]
pub mod a_plain_write_keeps_its_rows;
