//! # Store::Commitlog test: a committed transaction appends one row, a rolled-back one none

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

use Store::Commitlog;

mod Support;

use Support::Scratch;

fn Entry() -> Store::HostEntry::Type {
	Store::HostEntry::Type {
		Host:"Tauri".to_string(),

		From:"a".to_string(),

		To:"b".to_string(),

		Mode:"Disk".to_string(),
	}
}

#[test]
fn a_committed_write_appends_a_commitlog_row() {
	let At = Scratch("commit");

	Store::HostEntry::Write(&At, &[Entry()]).expect("write host entry");

	let Row = Commitlog::Read(&At).expect("read commitlog");

	assert_eq!(Row.len(), 1);

	assert_eq!(Row[0].Seq, 1);

	assert!(
		Row[0].Writes.iter().any(|Each| Each.starts_with("Host_Entry:1")),
		"the write set entry names the table and count: {:?}",
		Row[0].Writes
	);

	let Changes = Store::Fanout::Changes_Of(&Row[0].Writes);

	assert_eq!(Changes.len(), 1);

	assert_eq!(Changes[0].Table, "Host_Entry");

	assert_eq!(Changes[0].Added, vec!["Tauri/a"]);

	let _ = std::fs::remove_file(&At);
}

#[test]
fn a_rolled_back_transaction_leaves_no_commitlog_row() {
	let At = Scratch("rollback");

	let Hook = Store::Hook::Type {
		Id:"Store/Host_Entry/Bad".to_string(),

		Module:"Store".to_string(),

		Table:"Host_Entry".to_string(),

		Phase:"After".to_string(),

		Event:"Write".to_string(),

		Reducer:"No::Such_Reducer".to_string(),

		Order:1,
	};

	Store::Hook::Write(&At, &[Hook]).expect("write hook");

	let Before = Commitlog::Read(&At).expect("read commitlog").len();

	assert!(Store::HostEntry::Write(&At, &[Entry()]).is_err());

	let After = Commitlog::Read(&At).expect("read commitlog").len();

	assert_eq!(Before, After, "the rolled-back write appended no row");

	let _ = std::fs::remove_file(&At);
}
