//! # LibraryStore::Test::Listener: one bundled update per commit that touches a watched table
//!
//! ## Contract
//!
//! - `Listener::Batch(<At>, <Cursor>)` MUST return one update per commit
//!   touching a watched table, bundle every listener on those tables in that
//!   update, and resume after `<Cursor>`.
//! - `Listener::Rows(<At>, <Listener>)` MUST evaluate the listener's query and
//!   apply matching table filters; it MUST refuse an unknown listener by name
//!   (mechanism: `Result`).
//! - `Listener::Deltas(<At>, <Cursor>)` MUST report the keys inserted and
//!   deleted per commit and resume after `<Cursor>`.
//! - A commit touching no watched table MUST yield no batch update.
//!
//! ## Limits
//!
//! - Only `Host_Entry` listeners and a `Host=Tauri` filter are exercised;
//!   multi-table commits and delta ordering across tables are not covered.
//! - Error text is checked only for containing the listener id.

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

use LibraryStore::Listener;

mod Support;

use Support::Scratch;

fn Row(ID:&str, Table:&str) -> Listener::Type {
	Listener::Type {
		ID:ID.to_string(),

		Table:Table.to_string(),

		View:"HostEntries.md".to_string(),

		Where:String::new(),
	}
}

#[test]
fn a_commit_bundles_every_listener_on_its_tables() {
	let At = Scratch("batch");

	Listener::Write(
		&At,
		&[Row("L1", "Host_Entry"), Row("L2", "Host_Entry"), Row("L3", "Menu")],
	)
	.expect("write listeners");

	LibraryStore::Host::Entry::Write(
		&At,
		&[LibraryStore::Host::Entry::Type {
			From:"a".to_string(),
			Host:"Tauri".to_string(),
			Mode:"Disk".to_string(),
			To:"b".to_string(),
		}],
	)
	.expect("write host entry");

	let Batch = Listener::Batch(&At, 0).expect("batch");

	assert_eq!(Batch.len(), 1, "one update per commit");

	assert_eq!(Batch[0].Listeners, vec!["L1", "L2"]);

	let Cursor = Batch[0].Seq;

	assert!(Listener::Batch(&At, Cursor).expect("batch").is_empty());

	let _ = std::fs::remove_file(&At);
}

#[test]
fn rows_evaluates_the_listeners_query() {
	let At = Scratch("rows");

	Listener::Write(
		&At,
		&[Listener::Type {
			ID:"HostEntry/Tauri".to_string(),
			Table:"Host_Entry".to_string(),
			View:"HostEntries.md".to_string(),
			Where:"Host=Tauri".to_string(),
		}],
	)
	.expect("write listener");

	LibraryStore::Host::Entry::Write(
		&At,
		&[
			LibraryStore::Host::Entry::Type {
				From:"a".to_string(),
				Host:"Tauri".to_string(),
				Mode:"Disk".to_string(),
				To:"b".to_string(),
			},
			LibraryStore::Host::Entry::Type {
				From:"c".to_string(),
				Host:"VSCode".to_string(),
				Mode:"Disk".to_string(),
				To:"d".to_string(),
			},
		],
	)
	.expect("write host entries");

	let Rows = Listener::Rows(&At, "HostEntry/Tauri").expect("rows");

	assert_eq!(Rows.len(), 1);

	assert_eq!(Rows[0]["Host"], "Tauri");

	let Err(Why) = Listener::Rows(&At, "Missing") else {
		panic!("an unknown listener must be refused");
	};

	assert!(Why.contains("Missing"));

	let _ = std::fs::remove_file(&At);
}

#[test]
fn filters_restrict_the_listeners_rows() {

	let At = Scratch("filtered");

	LibraryStore::Filter::Write(
		&At,

		&[LibraryStore::Filter::Type {
			Expr:"Host=Tauri".to_string(),
			ID:"Host_Entry/TauriOnly".to_string(),
			Table:"Host_Entry".to_string(),
		}],
	)
	.expect("write filter");

	Listener::Write(
		&At,

		&[Listener::Type {
			ID:"HostEntry/All".to_string(),
			Table:"Host_Entry".to_string(),
			View:"HostEntries.md".to_string(),
			Where:String::new(),
		}],
	)
	.expect("write listener");

	LibraryStore::Host::Entry::Write(
		&At,

		&[
			LibraryStore::Host::Entry::Type {
				From:"a".to_string(),
				Host:"Tauri".to_string(),
				Mode:"Disk".to_string(),
				To:"b".to_string(),
			},

			LibraryStore::Host::Entry::Type {
				From:"c".to_string(),
				Host:"VSCode".to_string(),
				Mode:"Disk".to_string(),
				To:"d".to_string(),
			},
		],
	)
	.expect("write host entries");

	let Rows = Listener::Rows(&At, "HostEntry/All").expect("rows");

	assert_eq!(Rows.len(), 1, "the filter hides the VSCode row");

	assert_eq!(Rows[0]["Host"], "Tauri");

	let _ = std::fs::remove_file(&At);
}

#[test]
fn deltas_name_the_keys_added_and_removed_per_commit() {

	let At = Scratch("deltas");

	Listener::Write(
		&At,

		&[Listener::Type {
			ID:"L1".to_string(),
			Table:"Host_Entry".to_string(),
			View:"HostEntries.md".to_string(),
			Where:String::new(),
		}],
	)
	.expect("write listener");

	LibraryStore::Host::Entry::Write(
		&At,

		&[
			LibraryStore::Host::Entry::Type {
				From:"a".to_string(),
				Host:"Tauri".to_string(),
				Mode:"Disk".to_string(),
				To:"b".to_string(),
			},

			LibraryStore::Host::Entry::Type {
				From:"c".to_string(),
				Host:"VSCode".to_string(),
				Mode:"Disk".to_string(),
				To:"d".to_string(),
			},
		],
	)
	.expect("write host entries");

	let First = Listener::Deltas(&At, 0).expect("deltas");

	assert_eq!(First.len(), 1);

	assert_eq!(First[0].Inserts, vec!["Tauri/a", "VSCode/c"]);

	assert!(First[0].Deletes.is_empty());

	let Cursor = First[0].Seq;

	LibraryStore::Host::Entry::Write(
		&At,

		&[LibraryStore::Host::Entry::Type {
			From:"a".to_string(),
			Host:"Tauri".to_string(),
			Mode:"Disk".to_string(),
			To:"b".to_string(),
		}],
	)
	.expect("replace host entries");

	let Second = Listener::Deltas(&At, Cursor).expect("deltas");

	assert_eq!(Second.len(), 1);

	assert_eq!(Second[0].Inserts, vec!["Tauri/a"]);

	assert_eq!(Second[0].Deletes, vec!["VSCode/c"]);

	let Last = Second[0].Seq;

	assert!(Listener::Deltas(&At, Last).expect("deltas").is_empty());

	let _ = std::fs::remove_file(&At);
}

#[test]
fn a_commit_touching_no_watched_table_yields_no_update() {

	let At = Scratch("quiet");

	Listener::Write(&At, &[Row("L3", "Menu")]).expect("write listeners");

	LibraryStore::Host::Entry::Write(
		&At,

		&[LibraryStore::Host::Entry::Type {
			From:"a".to_string(),
			Host:"Tauri".to_string(),
			Mode:"Disk".to_string(),
			To:"b".to_string(),
		}],
	)
	.expect("write host entry");

	assert!(Listener::Batch(&At, 0).expect("batch").is_empty());

	let _ = std::fs::remove_file(&At);
}
