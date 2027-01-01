//! # LibraryStore::Test::Listener::rows_evaluates_the_listeners_query: rows evaluates the listeners query
//!
//! ## Contract
//!
//! - `Fn` pins the `rows_evaluates_the_listeners_query` case as authored.

#[test]
fn Fn() {
	let At = Scratch("rows");

	Listener::Write(
		&At,
		&[Listener::Type {
			ID: "HostEntry/Tauri".to_string(),
			Table: "Host_Entry".to_string(),
			View: "HostEntries.md".to_string(),
			Where: "Host=Tauri".to_string(),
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

	let Rows = Listener::Rows::Fn(&At, "HostEntry/Tauri").expect("rows");

	assert_eq!(Rows.len(), 1);

	assert_eq!(Rows[0]["Host"], "Tauri");

	let Err(Why) = Listener::Rows::Fn(&At, "Missing") else {
		panic!("an unknown listener must be refused");
	};

	assert!(Why.contains("Missing"));

	let _ = std::fs::remove_file(&At);
}

use std::path::PathBuf;

use LibraryStore::Projection::Listener;

use crate::Support::Shared::Scratch::Fn as Scratch;
