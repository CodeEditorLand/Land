//! # LibraryStore::Test::Junction::changed_bytes_make_the_junction_stale: changed bytes make the junction stale
//!
//! ## Contract
//!
//! - `Fn` pins the `changed_bytes_make_the_junction_stale` case as authored.

#[test]
fn Fn() {
	let Fixture = Fixture::New("stale");

	LibraryStore::Runtime::Publish::Fn(
		&Fixture.Store(),
		"Rest",
		"Tree",
		&Fixture.Tree(),
		"Server",
	)
	.expect("publishes");

	std::fs::write(Fixture.Root.join("tree").join("one.js"), "changed")
		.expect("file");

	let One = Junction::Fn(&Fixture.Store(), &Need("Rest", "Tree", "Server"))
		.expect("resolves");

	assert_eq!(One.State, State::Enum::Stale);

	assert!(
		One.Sentence().contains("digest mismatch"),
		"the refusal must name the mismatch, got: {}",
		One.Sentence()
	);
}

use std::{cell::Cell, path::Path};
use LibraryStore::Runtime::Junction::{self, Producer, State};
use LibraryStore::Runtime::Junction::Producer::Trait as Producer_Trait;
use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Shared::Need::Fn as Need;
