//! # LibraryStore::Test::Constraint::desired_round_trips_through_a_scratch_store: desired round trips through a scratch store
//!
//! ## Contract
//!
//! - `Fn` pins the `desired_round_trips_through_a_scratch_store` case as authored.

#[test]
fn Fn() {
	let Fixture = Fixture::New("roundtrip");

	let Store = Fixture.Store();

	let Rows = LibraryStore::Contract::Constraint::Defaults();

	LibraryStore::Contract::Constraint::Write(&Store, &Rows).expect("writes constraints");

	let Read =
		LibraryStore::Contract::Constraint::Read(&Store).expect("reads constraints");

	assert_eq!(Read, Rows);
}

use crate::Support::Shared::Fixture::Struct as Fixture;
