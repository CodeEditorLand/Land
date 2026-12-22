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

use std::path::PathBuf;

use redb::TableDefinition;
use LibraryStore::Family;

mod Support;

use Support::Scratch;

const Probe:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Event_Probe");

fn Write(At:&std::path::Path, Event:bool) -> Result<usize, String> {
	let Row = vec!["a".to_string(), "b".to_string()];

	Family::Write_Rows(
		At,
		"Event_Probe",
		Probe,
		&Row,
		|Each:&String| Each.clone(),
		|_Store:&std::path::Path, _Each:&String| Ok(()),
		None,
		false,
		None,
		Event,
	)
}

#[test]
fn an_event_write_leaves_no_rows_behind() {
	let At = Scratch("event");

	Write(&At, true).expect("write event");

	let Row =
		Family::Read_Rows::<String>(&At, Probe, |Each:&String| Each.clone())
			.expect("read probe");

	assert!(Row.is_empty(), "event rows are cleared at commit");

	let _ = std::fs::remove_file(&At);
}

#[test]
fn a_plain_write_keeps_its_rows() {
	let At = Scratch("plain");

	Write(&At, false).expect("write plain");

	let Row =
		Family::Read_Rows::<String>(&At, Probe, |Each:&String| Each.clone())
			.expect("read probe");

	assert_eq!(Row.len(), 2);

	let _ = std::fs::remove_file(&At);
}
