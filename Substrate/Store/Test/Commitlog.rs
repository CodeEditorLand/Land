//! # LibraryStore::Test::Commitlog: committed writes append a row, rollbacks do not
//!
//! ## Contract
//!
//! - A committed `HostEntry::Write` MUST append exactly one `Commitlog` row
//!   with `Seq` 1 and a write-set entry starting with `Host_Entry:1`.
//! - `Fanout::Changes_Of(<Writes>)` MUST report one change for table
//!   `Host_Entry` with the added key `Tauri/a`.
//! - A rolled-back transaction (a failing hook) MUST leave the commitlog length
//!   unchanged (mechanism: `Result` error from the write).
//!
//! ## Limits
//!
//! - Covers one table and one failing hook; it does not test sequence numbers
//!   beyond 1 or concurrent writers.
//! - Scratch files are removed at the end of each test.
//!
//! Because: the commitlog is the append-only record of committed writes, so
//! rollback must not touch it.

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

use LibraryStore::Commitlog;

mod Support;

use Support::Scratch;

fn Entry() -> LibraryStore::Host::Entry::Type {
	LibraryStore::Host::Entry::Type {
		From:"a".to_string(),

		Host:"Tauri".to_string(),

		Mode:"Disk".to_string(),

		To:"b".to_string(),
	}
}

#[test]
fn a_committed_write_appends_a_commitlog_row() {
	let At = Scratch("commit");

	LibraryStore::Host::Entry::Write(&At, &[Entry()])
		.expect("write host entry");

	let Row = Commitlog::Read(&At).expect("read commitlog");

	assert_eq!(Row.len(), 1);

	assert_eq!(Row[0].Seq, 1);

	assert!(
		Row[0].Writes.iter().any(|Each| Each.starts_with("Host_Entry:1")),
		"the write set entry names the table and count: {:?}",
		Row[0].Writes
	);

	let Changes = LibraryStore::Fanout::Changes_Of(&Row[0].Writes);

	assert_eq!(Changes.len(), 1);

	assert_eq!(Changes[0].Table, "Host_Entry");

	assert_eq!(Changes[0].Added, vec!["Tauri/a"]);

	let _ = std::fs::remove_file(&At);
}

#[test]
fn a_rolled_back_transaction_leaves_no_commitlog_row() {
	let At = Scratch("rollback");

	let Hook = LibraryStore::Hook::Type {
		Event:"Write".to_string(),

		ID:"Store/Host_Entry/Bad".to_string(),

		Module:"Store".to_string(),

		Order:1,

		Phase:"After".to_string(),

		Reducer:"No::Such_Reducer".to_string(),

		Table:"Host_Entry".to_string(),
	};

	LibraryStore::Hook::Write(&At, &[Hook]).expect("write hook");

	let Before = Commitlog::Read(&At).expect("read commitlog").len();

	assert!(LibraryStore::Host::Entry::Write(&At, &[Entry()]).is_err());

	let After = Commitlog::Read(&At).expect("read commitlog").len();

	assert_eq!(Before, After, "the rolled-back write appended no row");

	let _ = std::fs::remove_file(&At);
}
