//! # LibraryStore::Test::Round::Advance: round settling and in-place value changes
//!
//! ## Contract
//!
//! - `Round::Advance::Fn(<Store>)` MUST settle when a round sees no content
//!   change and MUST NOT settle after an in-place value change; the next round
//!   with no change MUST settle again.
//!
//! ## Limits
//!
//! - Scratch fixtures only; concurrent writers and rounds beyond four are not
//!   covered.
//! - Only `Rail` rows are changed between rounds.

use crate::Support::Fixture;

#[test]
fn a_round_settles_when_no_content_changes() {
	let Fixture = Fixture::New("round-settled");

	LibraryStore::Rail::Write(
		&Fixture.Store(),
		&[LibraryStore::Rail::Type {
			Digest:String::from("d1"),

			ID:String::from("cap/One"),

			Seq:1,

			State:String::from("On"),
		}],
	)
	.expect("write rail");

	let First = LibraryStore::Round::Advance::Fn(&Fixture.Store())
		.expect("first round");

	assert_eq!(First.Round, 1);

	assert!(!First.Settled, "the first round has no previous state");

	let Second = LibraryStore::Round::Advance::Fn(&Fixture.Store())
		.expect("second round");

	assert_eq!(Second.Round, 2);

	assert!(Second.Settled, "a second round with no content change settles");

	assert_eq!(Second.State, First.State);
}

#[test]
fn a_round_sees_an_in_place_value_change() {
	let Fixture = Fixture::New("round-value");

	let One = LibraryStore::Rail::Type {
		Digest:String::from("d1"),

		ID:String::from("cap/One"),

		Seq:1,

		State:String::from("On"),
	};

	LibraryStore::Rail::Write(&Fixture.Store(), &[One]).expect("write rail");

	let First =
		LibraryStore::Round::Advance::Fn(&Fixture.Store()).expect("first");

	let Second =
		LibraryStore::Round::Advance::Fn(&Fixture.Store()).expect("second");

	assert!(Second.Settled, "no change between the first two rounds");

	assert_eq!(Second.State, First.State);

	let Changed = LibraryStore::Rail::Type {
		Digest:String::from("d2"),

		ID:String::from("cap/One"),

		Seq:2,

		State:String::from("Off"),
	};

	LibraryStore::Rail::Write(&Fixture.Store(), &[Changed])
		.expect("change rail");

	let Third =
		LibraryStore::Round::Advance::Fn(&Fixture.Store()).expect("third");

	assert!(!Third.Settled, "an in-place value change must not look settled");

	assert_ne!(Third.State, Second.State);

	let Fourth =
		LibraryStore::Round::Advance::Fn(&Fixture.Store()).expect("fourth");

	assert!(Fourth.Settled, "a repeat with no change settles");

	assert_eq!(Fourth.State, Third.State);
}
