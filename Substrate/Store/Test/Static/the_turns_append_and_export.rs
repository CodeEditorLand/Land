//! # LibraryStore::Test::Static::the_turns_append_and_export: the turns append and export
//!
//! ## Contract
//!
//! - `Fn` pins the `the_turns_append_and_export` case as authored.

#[test]
fn Fn() {

	let Fixture = Fixture::New("turn");

	let Store = Fixture.Store();

	LibraryStore::Knowledge::Session::Ensure::Fn(&Store, "s1", "t0", "r", "c")
		.expect("session");

	assert_eq!(
		LibraryStore::Knowledge::Turn::Record::Fn(
			&Store,

			"s1",

			"Model",

			"state",

			&[],

			"a",

			"b",

			&[],

			"ok",
		)
		.expect("first turn")
		.Seq,

		1
	);

	assert_eq!(
		LibraryStore::Knowledge::Turn::Record::Fn(
			&Store,

			"s1",

			"Model",

			"diff",

			&[],

			"b",

			"c",

			&[],

			"ok",
		)
		.expect("second turn")
		.Seq,

		2
	);

	assert_eq!(
		LibraryStore::Knowledge::Turn::Read(&Store).expect("reads turns").len(),

		2,

		"append mode keeps both turns"
	);

	assert_eq!(
		LibraryStore::Knowledge::Turn::Export::Fn(&Store, "s1")
			.expect("exports")
			.lines()
			.count(),

		2,

		"one JSONL line per turn"
	);

	LibraryStore::Knowledge::Session::Finish::Fn(&Store, "s1", "t9")
		.expect("finishes");

	let Sessions =
		LibraryStore::Knowledge::Session::Read(&Store).expect("reads sessions");

	assert_eq!(Sessions.len(), 1);

	assert_eq!(Sessions[0].Ended, "t9", "the session row was updated in place");
}

use crate::Support::Shared::Fixture::Struct as Fixture;
