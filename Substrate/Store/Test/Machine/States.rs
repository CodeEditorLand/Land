//! # LibraryStore::Test::Machine::States: the state set of one machine
//!
//! ## Contract
//!
//! - `Machine::States::Fn` MUST return every `From` and `To` state of the named
//!   machine, sorted and deduplicated.
//! - Rows of another machine MUST be excluded from the state set.
//!
//! ## Limits
//!
//! - Pure projection over explicit fixture rows; no store is opened and the
//!   authored `Defaults()` table is not exercised here.

use LibraryStore::Machine;

use super::Row;

#[test]
fn States_Are_Derived_Sorted_And_Deduplicated() {

	let Rows = vec![
		Row("Document", "Dirty", "Save", "Clean", "Storage"),

		Row("Document", "Clean", "Edit", "Dirty", "Change"),

		Row("Document", "Dirty", "Edit", "Dirty", "Change"),

		Row("Document", "Clean", "Close", "Closed", "Window"),
	];

	let States = Machine::States::Fn(&Rows, "Document");

	assert_eq!(
		States,

		vec![
			String::from("Clean"),

			String::from("Closed"),

			String::from("Dirty"),
		],

		"every From and To state appears once, sorted"
	);
}

#[test]
fn States_Of_Another_Machine_Are_Excluded() {

	let Rows = vec![
		Row("Document", "Clean", "Edit", "Dirty", "Change"),

		Row("Document", "Dirty", "Save", "Clean", "Storage"),

		Row("Window", "Absent", "Create", "Visible", "Window"),

		Row("Window", "Visible", "Close", "Closed", "Window"),
	];

	let Document = Machine::States::Fn(&Rows, "Document");

	assert_eq!(
		Document,

		vec![String::from("Clean"), String::from("Dirty")],

		"Window states do not leak into Document"
	);

	for State in &Document {
		assert!(
			State != "Absent" && State != "Visible" && State != "Closed",

			"the Window state `{State}` is excluded"
		);
	}

	let Window = Machine::States::Fn(&Rows, "Window");

	assert_eq!(
		Window,

		vec![
			String::from("Absent"),

			String::from("Closed"),

			String::from("Visible"),
		],

		"Window derives only its own states"
	);

	assert!(Machine::States::Fn(&Rows, "Unknown").is_empty());
}
