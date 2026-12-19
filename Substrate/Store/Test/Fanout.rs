//! # Store::Fanout test: a write-set fans out to the views and hooks that react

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

use Store::{Fanout, Hook, View};

mod Support;

use Support::Scratch;

#[test]
fn a_write_set_fans_out_to_views_and_hooks() {
	let At = Scratch("plan");

	View::Write(
		&At,
		&[View::Type {
			Id:"Store/HostEntries".to_string(),
			Element:"Store".to_string(),
			Reads:vec!["Host_Entry".to_string()],
			Output:"HostEntries.md".to_string(),
			Derivation:"test".to_string(),
			Anonymous:false,
			Key:String::new(),
		}],
	)
	.expect("write view");

	Hook::Write(
		&At,
		&[Hook::Type {
			Id:"Store/Host_Entry/Keys".to_string(),
			Module:"Store".to_string(),
			Table:"Host_Entry".to_string(),
			Phase:"After".to_string(),
			Event:"Write".to_string(),
			Reducer:"Key::Collect".to_string(),
			Order:1,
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

	Store::HostEntry::Write(
		&At,
		&[Store::HostEntry::Type {
			Host:"Tauri".to_string(),
			From:"a".to_string(),
			To:"b".to_string(),
			Mode:"Disk".to_string(),
		}],
	)
	.expect("write host entry");

	let Table = Fanout::Last_Written(&At).expect("last written");

	assert_eq!(Table, vec!["Host_Entry"]);

	let Fan = Fanout::Last(&At).expect("last fanout");

	assert_eq!(Fan.Table, vec!["Host_Entry"]);

	let _ = std::fs::remove_file(&At);
}
