//! # LibraryStore::Test::Listener::a_commit_bundles_every_listener_on_its_tables: a commit bundles every listener on its tables
//!
//! ## Contract
//!
//! - `Fn` pins the `a_commit_bundles_every_listener_on_its_tables` case as authored.

use std::path::PathBuf;
use LibraryStore::Projection::Listener;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Projection::Listener::Row::Fn as Row;

#[test]
fn Fn() {
	let At = Scratch("batch");

	Listener::Write(
		&At,
		&[Row("L1", "Host_Entry"), Row("L2", "Host_Entry"), Row("L3", "Menu")],
	)
	.expect("write listeners");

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

	let Batch = Listener::Batch::Fn(&At, 0).expect("batch");

	assert_eq!(Batch.len(), 1, "one update per commit");

	assert_eq!(Batch[0].Listeners, vec!["L1", "L2"]);

	let Cursor = Batch[0].Seq;

	assert!(Listener::Batch::Fn(&At, Cursor).expect("batch").is_empty());

	let _ = std::fs::remove_file(&At);
}
