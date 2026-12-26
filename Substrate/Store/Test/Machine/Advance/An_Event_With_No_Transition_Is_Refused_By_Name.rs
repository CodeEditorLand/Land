//! # LibraryStore::Test::Machine::Advance::An_Event_With_No_Transition_Is_Refused_By_Name: An Event With No Transition Is Refused By Name
//!
//! ## Contract
//!
//! - `Fn` pins the `An_Event_With_No_Transition_Is_Refused_By_Name` case as
//!   authored.

#[test]
fn Fn() {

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

use LibraryStore::Lifecycle::Machine;

use crate::Support::Lifecycle::Machine::Row::Fn as Row;
