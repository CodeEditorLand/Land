//! # LibraryStore::Test::Machine::Advance::A_Declared_Transition_Advances_From_State_On_Event: A Declared Transition Advances From State On Event
//!
//! ## Contract
//!
//! - `Fn` pins the `A_Declared_Transition_Advances_From_State_On_Event` case as
//!   authored.

#[test]
fn Fn() {

	let Rows = vec![
		Row("Document", "Clean", "Edit", "Dirty", "Change"),

		Row("Document", "Dirty", "Save", "Clean", "Storage"),
	];

	assert_eq!(
		Machine::Advance::Fn(&Rows, "Document", "Clean", "Edit")
			.expect("the declared transition fires"),

		"Dirty"
	);

	assert_eq!(
		Machine::Advance::Fn(&Rows, "Document", "Dirty", "Save")
			.expect("the return transition fires"),

		"Clean"
	);
}

use LibraryStore::Lifecycle::Machine;

use crate::Support::Lifecycle::Machine::Row::Fn as Row;
