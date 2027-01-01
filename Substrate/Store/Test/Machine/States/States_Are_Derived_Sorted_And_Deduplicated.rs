//! # LibraryStore::Test::Machine::States::States_Are_Derived_Sorted_And_Deduplicated: States Are Derived Sorted And Deduplicated
//!
//! ## Contract
//!
//! - `Fn` pins the `States_Are_Derived_Sorted_And_Deduplicated` case as
//!   authored.

#[test]
fn Fn() {

	assert_eq!(
		Machine::States::Fn(
			&vec![
				Row("Document", "Dirty", "Save", "Clean", "Storage"),

				Row("Document", "Clean", "Edit", "Dirty", "Change"),

				Row("Document", "Dirty", "Edit", "Dirty", "Change"),

				Row("Document", "Clean", "Close", "Closed", "Window"),
			],

			"Document"
		),

		vec![
			String::from("Clean"),

			String::from("Closed"),

			String::from("Dirty"),
		],

		"every From and To state appears once, sorted"
	);
}

use LibraryStore::Lifecycle::Machine;

use crate::Support::Lifecycle::Machine::Row::Fn as Row;
