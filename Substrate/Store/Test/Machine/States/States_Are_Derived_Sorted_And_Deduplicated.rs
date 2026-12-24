//! # LibraryStore::Test::Machine::States::States_Are_Derived_Sorted_And_Deduplicated: States Are Derived Sorted And Deduplicated
//!
//! ## Contract
//!
//! - `Fn` pins the `States_Are_Derived_Sorted_And_Deduplicated` case as authored.

use LibraryStore::Lifecycle::Machine;
use crate::Support::Lifecycle::Machine::Row::Fn as Row;

#[test]
fn Fn() {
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
