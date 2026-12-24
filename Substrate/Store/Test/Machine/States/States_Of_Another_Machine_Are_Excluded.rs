//! # LibraryStore::Test::Machine::States::States_Of_Another_Machine_Are_Excluded: States Of Another Machine Are Excluded
//!
//! ## Contract
//!
//! - `Fn` pins the `States_Of_Another_Machine_Are_Excluded` case as authored.

#[test]
fn Fn() {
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

use LibraryStore::Lifecycle::Machine;
use crate::Support::Lifecycle::Machine::Row::Fn as Row;
