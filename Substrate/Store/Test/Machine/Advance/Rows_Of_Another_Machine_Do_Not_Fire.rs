//! # LibraryStore::Test::Machine::Advance::Rows_Of_Another_Machine_Do_Not_Fire: Rows Of Another Machine Do Not Fire
//!
//! ## Contract
//!
//! - `Fn` pins the `Rows_Of_Another_Machine_Do_Not_Fire` case as authored.

#[test]
fn Fn() {
	let Rows = vec![
		Row("Document", "Clean", "Edit", "Dirty", "Change"),
		Row("Document", "Dirty", "Save", "Clean", "Storage"),
		Row("Window", "Clean", "Edit", "Visible", "Window"),
	];

	let To = Machine::Advance::Fn(&Rows, "Document", "Clean", "Edit")
		.expect("the Document transition fires");

	assert_eq!(
		To, "Dirty",
		"the Window row with the same from/event is ignored"
	);

	let To = Machine::Advance::Fn(&Rows, "Window", "Clean", "Edit")
		.expect("the Window transition fires");

	assert_eq!(To, "Visible", "the Document row does not leak into Window");

	let Fault = Machine::Advance::Fn(&Rows, "Window", "Dirty", "Save")
		.expect_err("Window has no Save transition");

	assert!(
		Fault.contains("Window")
			&& Fault.contains("Dirty")
			&& Fault.contains("Save"),
		"a Document row does not fire for Window: {Fault}"
	);
}

use LibraryStore::Lifecycle::Machine;
use crate::Support::Lifecycle::Machine::Row::Fn as Row;
