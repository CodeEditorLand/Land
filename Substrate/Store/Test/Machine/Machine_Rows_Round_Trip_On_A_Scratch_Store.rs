//! # LibraryStore::Test::Machine::Machine_Rows_Round_Trip_On_A_Scratch_Store: Machine Rows Round Trip On A Scratch Store
//!
//! ## Contract
//!
//! - `Fn` pins the `Machine_Rows_Round_Trip_On_A_Scratch_Store` case as authored.

#[test]
fn Fn() {
	let At = Scratch("machine");

	let Rows = vec![
		Row("Document", "Clean", "Edit", "Dirty", "Change"),
		Row("Document", "Dirty", "Save", "Clean", "Storage"),
	];

	let Count = Machine::Write(&At, &Rows).expect("writes machine rows");

	assert_eq!(Count, 2);

	let Read = Machine::Read(&At).expect("reads machine rows");

	assert_eq!(Read, Rows);

	let _ = std::fs::remove_file(&At);
}

use std::path::Path;
use LibraryStore::Lifecycle::Machine;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Lifecycle::Machine::Row::Fn as Row;
