//! # LibraryStore::Test::Junction::an_unpublished_need_waits_and_is_named: an unpublished need waits and is named
//!
//! ## Contract
//!
//! - `Fn` pins the `an_unpublished_need_waits_and_is_named` case as authored.

#[test]
fn Fn() {
	let Fixture = Fixture::New("waiting");

	Fixture.Init();

	let One = Junction::Fn(&Fixture.Store(), &Need("Rest", "Tree", ""))
		.expect("resolves");

	assert_eq!(One.State, State::Enum::Waiting);

	assert_eq!(One.Label(), "Rest/Tree");

	assert_eq!(One.Sentence(), "Rest/Tree");

	let Board = Junction::All::Fn(
		&Fixture.Store(),
		&[Need("Rest", "Tree", ""), Need("Sky", "Pages", "")],
	)
	.expect("resolves");

	assert_eq!(Board.Published, 0);

	assert_eq!(Board.Junctions.len(), 2);

	assert_eq!(Board.Junctions[0].State, State::Enum::Waiting);

	assert_eq!(Board.Junctions[1].Sentence(), "Sky/Pages");
}

use std::{cell::Cell, path::Path};
use LibraryStore::Runtime::Junction::{self, Producer, State};
use LibraryStore::Runtime::Junction::Producer::Trait as Producer_Trait;
use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Shared::Need::Fn as Need;
