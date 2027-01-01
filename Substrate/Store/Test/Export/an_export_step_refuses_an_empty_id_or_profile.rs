//! # LibraryStore::Test::Export::an_export_step_refuses_an_empty_id_or_profile: an export step refuses an empty id or profile
//!
//! ## Contract
//!
//! - `Fn` pins the `an_export_step_refuses_an_empty_id_or_profile` case as
//!   authored.

#[test]
fn Fn() {

	let Fixture = Fixture::New("identity");

	let Store = Fixture.Store();

	assert!(
		LibraryStore::Workflow::Step::Write(
			&Store,

			&[LibraryStore::Workflow::Step::Type {
				ID:String::new(),
				..Step()
			}]
		)
		.is_err(),

		"an empty id is refused at write"
	);

	assert!(
		LibraryStore::Workflow::Step::Write(
			&Store,

			&[LibraryStore::Workflow::Step::Type {
				Profile:String::new(),
				..Step()
			}]
		)
		.is_err(),

		"an empty profile is refused at write"
	);

	assert!(
		LibraryStore::Workflow::Step::Write(
			&Store,

			&[LibraryStore::Workflow::Step::Type {
				Procedure:String::new(),
				..Step()
			}]
		)
		.is_err(),

		"an empty procedure is refused at write"
	);
}

use crate::Support::{
	Interface::Export::Step::Fn as Step,
	Shared::Fixture::Struct as Fixture,
};
