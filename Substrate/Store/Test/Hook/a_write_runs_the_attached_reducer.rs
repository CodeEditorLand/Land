//! # LibraryStore::Test::Hook::a_write_runs_the_attached_reducer: a write runs the attached reducer
//!
//! ## Contract
//!
//! - `Fn` pins the `a_write_runs_the_attached_reducer` case as authored.

#[test]
fn Fn() {
	let At = Scratch("write");

	Hook::Write(&At, &[Row("Store/HostEntry/Keys", 1)]).expect("write hook");

	LibraryStore::Interface::Host::Declaration::Entry::Write(
		&At,
		&[LibraryStore::Interface::Host::Declaration::Entry::Type {
			From:"a".to_string(),
			Host:"Tauri".to_string(),
			Mode:"Disk".to_string(),
			To:"b".to_string(),
		}],
	)
	.expect("write host entry");

	let Keys = LibraryStore::Inventory::Key::Read(&At).expect("keys");

	assert!(!Keys.is_empty(), "the attached Key::Collect reducer ran");

	let _ = std::fs::remove_file(&At);
}

use std::path::PathBuf;
use LibraryStore::Flow::Hook;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Flow::Hook::Row::Fn as Row;
