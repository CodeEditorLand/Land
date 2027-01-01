//! # LibraryStore::Test::Round::Advance::a_round_sees_an_in_place_value_change: a round sees an in place value change
//!
//! ## Contract
//!
//! - `Fn` pins the `a_round_sees_an_in_place_value_change` case as authored.

#[test]
fn Fn() {
	let Fixture = Fixture::New("round-value");

	let One = LibraryStore::Flow::Rail::Type {
		Digest: String::from("d1"),

		ID: String::from("cap/One"),

		Seq: 1,

		State: String::from("On"),
	};

	LibraryStore::Flow::Rail::Write(&Fixture.Store(), &[One])
		.expect("write rail");

	let First = LibraryStore::Flow::Round::Advance::Fn(&Fixture.Store())
		.expect("first");

	let Second = LibraryStore::Flow::Round::Advance::Fn(&Fixture.Store())
		.expect("second");

	assert!(Second.Settled, "no change between the first two rounds");

	assert_eq!(Second.State, First.State);

	let Changed = LibraryStore::Flow::Rail::Type {
		Digest: String::from("d2"),

		ID: String::from("cap/One"),

		Seq: 2,

		State: String::from("Off"),
	};

	LibraryStore::Flow::Rail::Write(&Fixture.Store(), &[Changed])
		.expect("change rail");

	let Third = LibraryStore::Flow::Round::Advance::Fn(&Fixture.Store())
		.expect("third");

	assert!(!Third.Settled, "an in-place value change must not look settled");

	assert_ne!(Third.State, Second.State);

	let Fourth = LibraryStore::Flow::Round::Advance::Fn(&Fixture.Store())
		.expect("fourth");

	assert!(Fourth.Settled, "a repeat with no change settles");

	assert_eq!(Fourth.State, Third.State);
}

use crate::Support::Shared::Fixture::Struct as Fixture;
