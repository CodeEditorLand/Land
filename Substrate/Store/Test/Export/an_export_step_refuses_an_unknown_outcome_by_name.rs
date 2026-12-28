//! # LibraryStore::Test::Export::an_export_step_refuses_an_unknown_outcome_by_name: an export step refuses an unknown outcome by name
//!
//! ## Contract
//!
//! - `Fn` pins the `an_export_step_refuses_an_unknown_outcome_by_name` case as
//!   authored.

#[test]
fn Fn() {

	let Fixture = Fixture::New("outcome");

	let Store = Fixture.Store();

	let Unknown = LibraryStore::Workflow::Step::Type {
		Outcome:String::from("Bogus"),
		..Step()
	};

	let Fault =
		LibraryStore::Workflow::Step::Write(&Store, &[Unknown]).unwrap_err();

	assert!(
		Fault.contains("Bogus"),

		"the refusal must name the outcome, got: {Fault}"
	);

	assert!(
		LibraryStore::Workflow::Step::Write(
			&Store,

			&[LibraryStore::Workflow::Step::Type {
				Outcome:String::new(),
				..Step()
			}]
		)
		.is_err(),

		"an empty outcome is refused at write"
	);
}

use crate::Support::{
	Interface::Export::Step::Fn as Step,
	Shared::Fixture::Struct as Fixture,
};
