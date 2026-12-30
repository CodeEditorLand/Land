//! # LibraryStore::Test::Constraint::selection_derive_reducer_writes_the_active_selection_and_a_reduction: selection derive reducer writes the active selection and a reduction
//!
//! ## Contract
//!
//! - `Fn` pins the
//!   `selection_derive_reducer_writes_the_active_selection_and_a_reduction`
//!   case as authored.

#[test]
fn Fn() {

	let Fixture = Fixture::New("reducer");

	let Store = Fixture.Store();

	LibraryStore::Contract::Constraint::Write(
		&Store,

		&LibraryStore::Contract::Constraint::Defaults(),
	)
	.expect("writes constraints");

	LibraryStore::Contract::Capability::Write(
		&Store,

		&LibraryStore::Contract::Capability::Defaults(),
	)
	.expect("writes capabilities");

	LibraryStore::Contract::Composition::Write(
		&Store,

		&LibraryStore::Contract::Composition::Defaults(),
	)
	.expect("writes compositions");

	let Summary = LibraryStore::Flow::Reducer::Run(&Store, "Selection::Derive")
		.expect("runs Selection::Derive");

	assert!(
		Summary.contains("Selection::Derive"),

		"the summary names the reducer: {Summary}"
	);

	let Active = LibraryStore::Contract::Selection::Active::Fn(&Store)
		.expect("active selection");

	assert_eq!(Active.ID, "Active");

	assert_eq!(Active.Composition, "Desktop+Sky");

	assert_eq!(Active.Host, "Desktop");

	let Reductions =
		LibraryStore::Flow::Reduction::Read(&Store).expect("reads reductions");

	assert!(
		Reductions
			.iter()
			.any(|Each| Each.Reducer == "Selection::Derive" && Each.Seq == 1),

		"a reduction row was appended: {Reductions:?}"
	);
}

use crate::Support::Shared::Fixture::Struct as Fixture;
