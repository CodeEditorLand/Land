//! # LibraryStore::Test::Listener::a_commit_touching_no_watched_table_yields_no_update: a commit touching no watched table yields no update
//!
//! ## Contract
//!
//! - `Fn` pins the `a_commit_touching_no_watched_table_yields_no_update` case as authored.

use std::path::PathBuf;
use LibraryStore::Projection::Listener;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Projection::Listener::Row::Fn as Row;

#[test]
fn Fn() {
	let At = Scratch("quiet");

	Listener::Write(&At, &[Row("L3", "Menu")]).expect("write listeners");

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

	assert!(Listener::Batch::Fn(&At, 0).expect("batch").is_empty());

	let _ = std::fs::remove_file(&At);
}
