//! # LibraryStore::Test::Export::export_consistent_passes_on_a_scratch_store: export consistent passes on a scratch store
//!
//! ## Contract
//!
//! - `Fn` pins the `export_consistent_passes_on_a_scratch_store` case as authored.

#[test]
fn Fn() {
	let Fixture = Fixture::New("consistent");

	let Store = Fixture.Store();

	LibraryStore::Workflow::Step::Write(&Store, &[Step()]).expect("writes the step");

	let Problems = LibraryStore::Workflow::Step::Consistent(&Store)
		.expect("runs the consistent check");

	assert!(Problems.is_empty(), "a valid step has no problems: {Problems:?}");

	let Descriptor = LibraryStore::Foundation::Family::All::Fn()
		.into_iter()
		.find(|Each| Each.Name == "Step")
		.expect("the step family is registered");

	assert_eq!(Descriptor.Check, "Step_Consistent");
}

use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Interface::Export::Step::Fn as Step;
