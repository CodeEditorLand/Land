//! # LibraryStore::Test::Schedule: timed triggers are rows and due rows run once
//!
//! ## Contract
//!
//! - `Schedule::Due(<At>, <Now>)` MUST return only rows whose time is at or
//!   before `<Now>`.
//! - `Schedule::Run_Due(<At>, <Now>)` MUST run due `Reducer` rows, remove a
//!   `Once` row, advance an `Every:<Seconds>` row to `<Now>` plus its interval,
//!   and report the `(ID, Result)` outcomes.
//! - A `Procedure` row MUST run outside the reducer transaction, and
//!   `Procedure::Dispatch` MUST refuse to run inside a transaction (mechanism:
//!   `Result`).
//! - `Schedule::Write` MUST refuse an unknown `Kind` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Uses fixed ISO timestamps and a fixed reducer; real wall-clock scheduling
//!   and interval drift are not covered.
//! - Only `Reducer` and `Procedure` kinds with `Once`/`Every` repeats are
//!   exercised.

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

use LibraryStore::Schedule;

mod Support;

use Support::Scratch;

fn Row(ID:&str, At:&str, Repeat:&str) -> Schedule::Type {
	Schedule::Type {
		At:At.to_string(),

		ID:ID.to_string(),

		Kind:"Reducer".to_string(),

		Repeat:Repeat.to_string(),

		Target:"Key::Collect".to_string(),
	}
}

#[test]
fn due_returns_only_the_rows_at_or_before_now() {
	let At = Scratch("due");

	Schedule::Write(
		&At,
		&[
			Row("Later", "2099-01-01T00:00:00Z", "Once"),
			Row("Now", "2026-12-18T02:00:00Z", "Once"),
		],
	)
	.expect("write schedules");

	let Due = Schedule::Due(&At, "2026-12-18T02:00:00Z").expect("due");

	let IDs:Vec<&str> = Due.iter().map(|Each| Each.ID.as_str()).collect();

	assert_eq!(IDs, vec!["Now"]);

	let _ = std::fs::remove_file(&At);
}

#[test]
fn run_due_runs_a_once_reducer_and_removes_the_row() {

	let At = Scratch("run");

	Schedule::Write(&At, &[Row("Once", "2026-12-18T02:00:00Z", "Once")])
		.expect("write schedule");

	let Ran = Schedule::Run_Due(&At, "2026-12-18T02:00:00Z").expect("run due");

	assert_eq!(Ran.len(), 1);

	assert_eq!(Ran[0].0, "Once");

	let Remaining = Schedule::Read(&At).expect("remaining");

	assert!(Remaining.is_empty(), "the Once row was removed");

	let Keys = LibraryStore::Key::Read(&At).expect("keys");

	assert!(!Keys.is_empty(), "the reducer ran");

	let _ = std::fs::remove_file(&At);
}

#[test]
fn an_interval_runs_and_advances_to_now_plus_seconds() {

	let At = Scratch("every");

	Schedule::Write(&At, &[Row("Every", "Every:60", "Every")])
		.expect("write schedule");

	let Now = "2026-12-18T02:00:00Z";

	let Ran = Schedule::Run_Due(&At, Now).expect("run due");

	assert_eq!(Ran.len(), 1);

	let Rows = Schedule::Read(&At).expect("rows");

	assert_eq!(Rows.len(), 1, "the Every row stays");

	assert_eq!(Rows[0].At, "Every:60@2026-12-18T02:01:00Z");

	assert!(Schedule::Due(&At, Now).expect("due").is_empty());

	assert_eq!(
		Schedule::Due(&At, "2026-12-18T02:01:00Z").expect("due").len(),

		1
	);

	let _ = std::fs::remove_file(&At);
}

#[test]
fn a_procedure_schedule_runs_outside_the_reducer_transaction() {

	let At = Scratch("procedure");

	let mut Proc = Row("Proc", "2026-12-18T02:00:00Z", "Once");

	Proc.Kind = "Procedure".to_string();

	Schedule::Write(&At, &[Proc]).expect("write schedule");

	let Ran = Schedule::Run_Due(&At, "2026-12-18T02:00:00Z").expect("run due");

	assert_eq!(Ran.len(), 1);

	assert!(Schedule::Read(&At).expect("rows").is_empty());

	assert!(!LibraryStore::Key::Read(&At).expect("keys").is_empty());

	let _ = std::fs::remove_file(&At);
}

#[test]
fn a_procedure_refuses_to_run_inside_a_transaction() {

	let At = Scratch("proc-txn");

	LibraryStore::Family::Txn(&At, || {
		let Err(Why) = LibraryStore::Procedure::Dispatch(&At, "Key::Collect") else {
			panic!("a procedure must not run inside a transaction");
		};

		assert!(Why.contains("inside a transaction"), "{Why}");

		Ok(())
	})
	.expect("txn");

	let _ = std::fs::remove_file(&At);
}

#[test]
fn a_bad_kind_is_refused() {

	let At = Scratch("refuse");

	let mut Bad = Row("Bad", "2026-12-18T02:00:00Z", "Once");

	Bad.Kind = "Query".to_string();

	assert!(Schedule::Write(&At, &[Bad]).is_err());

	let _ = std::fs::remove_file(&At);
}
