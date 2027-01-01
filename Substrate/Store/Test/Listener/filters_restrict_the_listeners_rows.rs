//! # LibraryStore::Test::Listener::filters_restrict_the_listeners_rows: filters restrict the listeners rows
//!
//! ## Contract
//!
//! - `Fn` pins the `filters_restrict_the_listeners_rows` case as authored.

#[test]
fn Fn() {
	let At = Scratch("filtered");

	LibraryStore::Projection::Filter::Write(
		&At,
		&[LibraryStore::Projection::Filter::Type {
			Expr: "Host=Tauri".to_string(),
			ID: "Host_Entry/TauriOnly".to_string(),
			Table: "Host_Entry".to_string(),
		}],
	)
	.expect("write filter");

	Listener::Write(
		&At,
		&[Listener::Type {
			ID: "HostEntry/All".to_string(),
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

	let Rows = Listener::Rows::Fn(&At, "HostEntry/All").expect("rows");

	assert_eq!(Rows.len(), 1, "the filter hides the VSCode row");

	assert_eq!(Rows[0]["Host"], "Tauri");

	let _ = std::fs::remove_file(&At);
}

use std::path::PathBuf;

use LibraryStore::Projection::Listener;

use crate::Support::Shared::Scratch::Fn as Scratch;
