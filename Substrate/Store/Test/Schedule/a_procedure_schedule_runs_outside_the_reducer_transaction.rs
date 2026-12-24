//! # LibraryStore::Test::Schedule::a_procedure_schedule_runs_outside_the_reducer_transaction: a procedure schedule runs outside the reducer transaction
//!
//! ## Contract
//!
//! - `Fn` pins the `a_procedure_schedule_runs_outside_the_reducer_transaction` case as authored.

#[test]
fn Fn() {
	let At = Scratch("procedure");

	let mut Proc = Row("Proc", "2026-12-18T02:00:00Z", "Once");

	Proc.Kind = "Procedure".to_string();

	Schedule::Write(&At, &[Proc]).expect("write schedule");

	let Ran = Schedule::Run_Due::Fn(&At, "2026-12-18T02:00:00Z").expect("run due");

	assert_eq!(Ran.len(), 1);

	assert!(Schedule::Read(&At).expect("rows").is_empty());

	assert!(!LibraryStore::Inventory::Key::Read(&At).expect("keys").is_empty());

	let _ = std::fs::remove_file(&At);
}

use std::path::PathBuf;
use LibraryStore::Flow::Schedule;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Flow::Schedule::Row::Fn as Row;
