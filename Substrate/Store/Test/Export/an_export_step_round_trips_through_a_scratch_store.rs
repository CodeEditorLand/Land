//! # LibraryStore::Test::Export::an_export_step_round_trips_through_a_scratch_store: an export step round trips through a scratch store
//!
//! ## Contract
//!
//! - `Fn` pins the `an_export_step_round_trips_through_a_scratch_store` case as authored.

#[test]
fn Fn() {
	let Fixture = Fixture::New("roundtrip");

	let Store = Fixture.Store();

	let Row = Step();

	LibraryStore::Workflow::Step::Write(&Store, &[Row.clone()]).expect("writes the step");

	let Rows = LibraryStore::Workflow::Step::Read(&Store).expect("reads the steps");

	assert_eq!(Rows, vec![Row]);
}

use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Interface::Export::Step::Fn as Step;
