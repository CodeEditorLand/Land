//! # LibraryStore::Test::Constraint::selection_defaults_equal_the_solver_on_default_rows: selection defaults equal the solver on default rows
//!
//! ## Contract
//!
//! - `Fn` pins the `selection_defaults_equal_the_solver_on_default_rows` case
//!   as authored.

#[test]
fn Fn() {

	let Wanted = LibraryStore::Contract::Constraint::Defaults()
		.into_iter()
		.find(|Each| Each.ID == "Active")
		.expect("the active constraint row");

	let Compositions = LibraryStore::Contract::Composition::Defaults();

	let Capabilities = LibraryStore::Contract::Capability::Defaults();

	let Derived = LibraryStore::Contract::Selection::Derive::Fn(
		&Wanted,

		&Compositions,

		&Capabilities,
	)
	.expect("derives the default selection");

	let Defaults = LibraryStore::Contract::Selection::Defaults();

	assert_eq!(Defaults, vec![Derived]);

	assert_eq!(Defaults.len(), 1);

	assert_eq!(Defaults[0].ID, "Active");

	assert_eq!(Defaults[0].Composition, "Desktop+Sky");

	assert_eq!(Defaults[0].Host, "Desktop");
}

use crate::Support::Shared::Fixture::Struct as Fixture;
