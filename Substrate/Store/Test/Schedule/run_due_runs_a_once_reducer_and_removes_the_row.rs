//! # LibraryStore::Test::Schedule::run_due_runs_a_once_reducer_and_removes_the_row: run due runs a once reducer and removes the row
//!
//! ## Contract
//!
//! - `Fn` pins the `run_due_runs_a_once_reducer_and_removes_the_row` case as
//!   authored.

#[test]
fn Fn() {

	let At = Scratch("run");

	Schedule::Write(&At, &[Row("Once", "2026-12-18T02:00:00Z", "Once")])
		.expect("write schedule");

	let Ran =
		Schedule::Run_Due::Fn(&At, "2026-12-18T02:00:00Z").expect("run due");

	assert_eq!(Ran.len(), 1);

	assert_eq!(Ran[0].0, "Once");

	assert!(
		Schedule::Read(&At).expect("remaining").is_empty(),

		"the Once row was removed"
	);

	assert!(
		!LibraryStore::Inventory::Key::Read(&At).expect("keys").is_empty(),

		"the reducer ran"
	);

	let _ = std::fs::remove_file(&At);
}

use std::path::PathBuf;

use LibraryStore::Flow::Schedule;

use crate::Support::{
	Flow::Schedule::Row::Fn as Row,
	Shared::Scratch::Fn as Scratch,
};
