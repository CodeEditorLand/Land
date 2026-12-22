//! # LibraryStore::Test::Hook: hook rows attach a reducer to a table write
//!
//! ## Contract
//!
//! - `Hook::Attached(<At>, <Table>, <Phase>)` MUST return the matching hooks
//!   ordered by `Order` then `ID`.
//! - `Hook::Dispatch(<At>, <Table>, <Phase>)` MUST run the attached reducers
//!   and return their `(ID, Result)` outcomes.
//! - A family write MUST run its attached `After` reducer; a failing reducer
//!   MUST fail the write and roll back the table rows (mechanism: `Result`).
//! - Refuses a hook with an unknown phase at write time (mechanism: `Result`
//!   from `Hook::Write`).
//!
//! ## Limits
//!
//! - Only `Write`/`After` hooks on `Host_Entry` with `Key::Collect` and one
//!   unknown reducer are covered.
//! - Ordering is asserted only for two rows with distinct orders; equal-order
//!   tie-breaking is not exercised.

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

use LibraryStore::Hook;

mod Support;

use Support::Scratch;

fn Row(ID:&str, Order:u32) -> Hook::Type {
	Hook::Type {
		Event:"Write".to_string(),

		ID:ID.to_string(),

		Module:"Store".to_string(),

		Order,

		Phase:"After".to_string(),

		Reducer:"Key::Collect".to_string(),

		Table:"Host_Entry".to_string(),
	}
}

#[test]
fn attached_orders_by_order_then_id() {
	let At = Scratch("order");

	Hook::Write(&At, &[Row("B", 2), Row("A", 1)]).expect("write hooks");

	let Rows = Hook::Attached(&At, "Host_Entry", "After").expect("attached");

	let IDs:Vec<&str> = Rows.iter().map(|Each| Each.ID.as_str()).collect();

	assert_eq!(IDs, vec!["A", "B"]);

	let _ = std::fs::remove_file(&At);
}

#[test]
fn dispatch_runs_the_attached_reducer() {
	let At = Scratch("dispatch");

	Hook::Write(&At, &[Row("Store/HostEntry/Keys", 1)]).expect("write hook");

	let Ran = Hook::Dispatch(&At, "Host_Entry", "After").expect("dispatch");

	assert_eq!(Ran.len(), 1);

	assert_eq!(Ran[0].0, "Store/HostEntry/Keys");

	let _ = std::fs::remove_file(&At);
}

#[test]
fn a_write_runs_the_attached_reducer() {
	let At = Scratch("write");

	Hook::Write(&At, &[Row("Store/HostEntry/Keys", 1)]).expect("write hook");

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

	let Keys = LibraryStore::Key::Read(&At).expect("keys");

	assert!(!Keys.is_empty(), "the attached Key::Collect reducer ran");

	let _ = std::fs::remove_file(&At);
}

#[test]
fn a_hook_with_an_unknown_phase_is_refused() {
	let At = Scratch("refuse");

	let mut Bad = Row("Bad", 1);

	Bad.Phase = "During".to_string();

	assert!(Hook::Write(&At, &[Bad]).is_err());

	let _ = std::fs::remove_file(&At);
}

#[test]
fn a_failing_hook_rolls_back_the_write() {
	let At = Scratch("rollback");

	let mut Bad = Row("Store/HostEntry/Bad", 1);

	Bad.Reducer = "No::Such_Reducer".to_string();

	Hook::Write(&At, &[Bad]).expect("write hook");

	let Outcome = LibraryStore::Host::Entry::Write(
		&At,
		&[LibraryStore::Host::Entry::Type {
			From:"a".to_string(),
			Host:"Tauri".to_string(),
			Mode:"Disk".to_string(),
			To:"b".to_string(),
		}],
	);

	assert!(Outcome.is_err(), "the hook fails the write");

	let Entries =
		LibraryStore::Host::Entry::Read(&At).expect("read host entries");

	assert!(
		Entries.is_empty(),
		"the failed hook rolled the write back with it"
	);

	let _ = std::fs::remove_file(&At);
}
