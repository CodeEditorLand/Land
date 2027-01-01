//! # LibraryStore::Test::Round::Advance::a_round_settles_when_no_content_changes: a round settles when no content changes
//!
//! ## Contract
//!
//! - `Fn` pins the `a_round_settles_when_no_content_changes` case as authored.

#[test]
fn Fn() {
	let Fixture = Fixture::New("round-settled");

	LibraryStore::Flow::Rail::Write(
		&Fixture.Store(),
		&[LibraryStore::Flow::Rail::Type {
			Digest: String::from("d1"),

			ID: String::from("cap/One"),

			Seq: 1,

			State: String::from("On"),
		}],
	)
	.expect("write rail");

	let First = LibraryStore::Flow::Round::Advance::Fn(&Fixture.Store())
		.expect("first round");

	assert_eq!(First.Round, 1);

	assert!(!First.Settled, "the first round has no previous state");

	let Second = LibraryStore::Flow::Round::Advance::Fn(&Fixture.Store())
		.expect("second round");

	assert_eq!(Second.Round, 2);

	assert!(Second.Settled, "a second round with no content change settles");

	assert_eq!(Second.State, First.State);
}

use crate::Support::Shared::Fixture::Struct as Fixture;
