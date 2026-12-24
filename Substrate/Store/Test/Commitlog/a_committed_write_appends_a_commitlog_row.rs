//! # LibraryStore::Test::Commitlog::a_committed_write_appends_a_commitlog_row: a committed write appends a commitlog row
//!
//! ## Contract
//!
//! - `Fn` pins the `a_committed_write_appends_a_commitlog_row` case as authored.

use std::path::PathBuf;
use LibraryStore::Flow::Commitlog;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Flow::Commitlog::Entry::Fn as Entry;

#[test]
fn Fn() {
	let At = Scratch("commit");

	LibraryStore::Interface::Host::Declaration::Entry::Write(&At, &[Entry()])
		.expect("write host entry");

	let Row = Commitlog::Read(&At).expect("read commitlog");

	assert_eq!(Row.len(), 1);

	assert_eq!(Row[0].Seq, 1);

	assert!(
		Row[0].Writes.iter().any(|Each| Each.starts_with("Host_Entry:1")),
		"the write set entry names the table and count: {:?}",
		Row[0].Writes
	);

	let Changes = LibraryStore::Flow::Fanout::Changes_Of::Fn(&Row[0].Writes);

	assert_eq!(Changes.len(), 1);

	assert_eq!(Changes[0].Table, "Host_Entry");

	assert_eq!(Changes[0].Added, vec!["Tauri/a"]);

	let _ = std::fs::remove_file(&At);
}
