//! # LibraryStore::Test::Listener::deltas_name_the_keys_added_and_removed_per_commit: deltas name the keys added and removed per commit
//!
//! ## Contract
//!
//! - `Fn` pins the `deltas_name_the_keys_added_and_removed_per_commit` case as
//!   authored.

#[test]
fn Fn() {
	let At = Scratch("deltas");

	Listener::Write(
		&At,
		&[Listener::Type {
			ID: "L1".to_string(),
			Table: "Host_Entry".to_string(),
			View: "HostEntries.md".to_string(),
			Where: String::new(),
		}],
	)
	.expect("write listener");

	LibraryStore::Interface::Host::Declaration::Entry::Write(
		&At,
		&[
			LibraryStore::Interface::Host::Declaration::Entry::Type {
				From: "a".to_string(),
				Host: "Tauri".to_string(),
				Mode: "Disk".to_string(),
				To: "b".to_string(),
			},
			LibraryStore::Interface::Host::Declaration::Entry::Type {
				From: "c".to_string(),
				Host: "VSCode".to_string(),
				Mode: "Disk".to_string(),
				To: "d".to_string(),
			},
		],
	)
	.expect("write host entries");

	let First = Listener::Deltas::Fn(&At, 0).expect("deltas");

	assert_eq!(First.len(), 1);

	assert_eq!(First[0].Inserts, vec!["Tauri/a", "VSCode/c"]);

	assert!(First[0].Deletes.is_empty());

	let Cursor = First[0].Seq;

	LibraryStore::Interface::Host::Declaration::Entry::Write(
		&At,
		&[LibraryStore::Interface::Host::Declaration::Entry::Type {
			From: "a".to_string(),
			Host: "Tauri".to_string(),
			Mode: "Disk".to_string(),
			To: "b".to_string(),
		}],
	)
	.expect("replace host entries");

	let Second = Listener::Deltas::Fn(&At, Cursor).expect("deltas");

	assert_eq!(Second.len(), 1);

	assert_eq!(Second[0].Inserts, vec!["Tauri/a"]);

	assert_eq!(Second[0].Deletes, vec!["VSCode/c"]);

	assert!(
		Listener::Deltas::Fn(&At, Second[0].Seq).expect("deltas").is_empty()
	);

	let _ = std::fs::remove_file(&At);
}

use std::path::PathBuf;

use LibraryStore::Projection::Listener;

use crate::Support::Shared::Scratch::Fn as Scratch;
