//! # LibraryStore::Test::Hook::a_failing_hook_rolls_back_the_write: a failing hook rolls back the write
//!
//! ## Contract
//!
//! - `Fn` pins the `a_failing_hook_rolls_back_the_write` case as authored.

#[test]
fn Fn() {
	let At = Scratch("rollback");

	let mut Bad = Row("Store/HostEntry/Bad", 1);

	Bad.Reducer = "No::Such_Reducer".to_string();

	Hook::Write(&At, &[Bad]).expect("write hook");

	let Outcome = LibraryStore::Interface::Host::Declaration::Entry::Write(
		&At,
		&[LibraryStore::Interface::Host::Declaration::Entry::Type {
			From:"a".to_string(),
			Host:"Tauri".to_string(),
			Mode:"Disk".to_string(),
			To:"b".to_string(),
		}],
	);

	assert!(Outcome.is_err(), "the hook fails the write");

	let Entries =
		LibraryStore::Interface::Host::Declaration::Entry::Read(&At).expect("read host entries");

	assert!(
		Entries.is_empty(),
		"the failed hook rolled the write back with it"
	);

	let _ = std::fs::remove_file(&At);
}

use std::path::PathBuf;
use LibraryStore::Flow::Hook;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Flow::Hook::Row::Fn as Row;
