//! # LibraryStore::Test::Fanout: a write-set fans out to the views and hooks that react
//!
//! ## Contract
//!
//! - `Fanout::Plan(<At>, <Tables>)` MUST return the view ids reading any listed
//!   table and the hook ids attached to any listed table.
//! - `Fanout::Last_Written(<At>)` MUST return the tables in the last commitlog
//!   write-set, and `Fanout::Last(<At>)` MUST expose the same set in its
//!   `Table` field.
//! - Refuses a plan or lookup when the store cannot be read (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Covers one view and one hook on `Host_Entry`; ordering and multi-table
//!   fanout beyond the asserted vectors are not tested.
//! - Does not execute reducers or refresh views; it only inspects the planned
//!   ids.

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

use LibraryStore::{Fanout, Hook, View};

mod Support;

use Support::Scratch;

#[test]
fn a_write_set_fans_out_to_views_and_hooks() {
	let At = Scratch("plan");

	View::Write(
		&At,
		&[View::Type {
			Anonymous:false,
			Derivation:"test".to_string(),
			Element:"Store".to_string(),
			ID:"Store/HostEntries".to_string(),
			Key:String::new(),
			Output:"HostEntries.md".to_string(),
			Reads:vec!["Host_Entry".to_string()],
		}],
	)
	.expect("write view");

	Hook::Write(
		&At,
		&[Hook::Type {
			Event:"Write".to_string(),
			ID:"Store/Host_Entry/Keys".to_string(),
			Module:"Store".to_string(),
			Order:1,
			Phase:"After".to_string(),
			Reducer:"Key::Collect".to_string(),
			Table:"Host_Entry".to_string(),
		}],
	)
	.expect("write hook");

	let Plan = Fanout::Plan(&At, &["Host_Entry".to_string()]).expect("plan");

	assert_eq!(Plan.Views, vec!["Store/HostEntries"]);

	assert_eq!(Plan.Hooks, vec!["Store/Host_Entry/Keys"]);

	let Empty = Fanout::Plan(&At, &["Menu".to_string()]).expect("empty plan");

	assert!(Empty.Views.is_empty() && Empty.Hooks.is_empty());

	let _ = std::fs::remove_file(&At);
}

#[test]
fn last_written_reads_the_commitlog_write_set() {
	let At = Scratch("last");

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

	let Table = Fanout::Last_Written(&At).expect("last written");

	assert_eq!(Table, vec!["Host_Entry"]);

	let Fan = Fanout::Last(&At).expect("last fanout");

	assert_eq!(Fan.Table, vec!["Host_Entry"]);

	let _ = std::fs::remove_file(&At);
}
