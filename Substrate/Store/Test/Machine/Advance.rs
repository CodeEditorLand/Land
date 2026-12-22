//! # LibraryStore::Test::Machine::Advance: the pure `(state, event) -> state` reducer
//!
//! ## Contract
//!
//! - `Machine::Advance::Fn` MUST return the `To` state of the declared
//!   transition for the named machine, state and event.
//! - An event with no transition from the current state MUST be refused naming
//!   the machine, state and event (mechanism: `Result`).
//! - A row of another machine MUST NOT fire for the queried machine.
//!
//! ## Limits
//!
//! - Pure lookup over explicit fixture rows; no store is opened and the
//!   authored `Defaults()` table is not exercised here.

use LibraryStore::Machine;

use super::Row;

#[test]
fn A_Declared_Transition_Advances_From_State_On_Event() {

	let Rows = vec![
		Row("Document", "Clean", "Edit", "Dirty", "Change"),

		Row("Document", "Dirty", "Save", "Clean", "Storage"),
	];

	let To = Machine::Advance::Fn(&Rows, "Document", "Clean", "Edit")
		.expect("the declared transition fires");

	assert_eq!(To, "Dirty");

	let Back = Machine::Advance::Fn(&Rows, "Document", "Dirty", "Save")
		.expect("the return transition fires");

	assert_eq!(Back, "Clean");
}

#[test]
fn An_Event_With_No_Transition_Is_Refused_By_Name() {

	let Rows = vec![Row("Document", "Clean", "Edit", "Dirty", "Change")];

	let Fault = Machine::Advance::Fn(&Rows, "Document", "Closed", "Edit")
		.expect_err("no transition from Closed");

	assert!(
		Fault.contains("Document")
			&& Fault.contains("Closed")
			&& Fault.contains("Edit"),

		"the refusal names the machine, state and event: {Fault}"
	);

	let Fault = Machine::Advance::Fn(&Rows, "Document", "Clean", "Save")
		.expect_err("no transition for Save");

	assert!(
		Fault.contains("Document")
			&& Fault.contains("Clean")
			&& Fault.contains("Save"),

		"the refusal names the machine, state and event: {Fault}"
	);
}

#[test]
fn Rows_Of_Another_Machine_Do_Not_Fire() {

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
