//! # LibraryStore::Test::Junction::a_variant_constraint_is_named_not_silently_loosened: a variant constraint is named not silently loosened
//!
//! ## Contract
//!
//! - `Fn` pins the `a_variant_constraint_is_named_not_silently_loosened` case as authored.

#[test]
fn Fn() {
	let Fixture = Fixture::New("variant");

	LibraryStore::Runtime::Publish::Fn(
		&Fixture.Store(),
		"Rest",
		"Tree",
		&Fixture.Tree(),
		"Static",
	)
	.expect("publishes");

	let One = Junction::Fn(&Fixture.Store(), &Need("Rest", "Tree", "Server"))
		.expect("resolves");

	assert_eq!(One.State, State::Enum::Waiting);

	assert_eq!(One.Sentence(), "Rest/Tree (variant Server)");

	// An empty variant means "any": the same artefact closes a loose need.
	let Loose = Junction::Fn(&Fixture.Store(), &Need("Rest", "Tree", ""))
		.expect("resolves");

	assert_eq!(Loose.State, State::Enum::Closed);
}

use std::{cell::Cell, path::Path};
use LibraryStore::Runtime::Junction::{self, Producer, State};
use LibraryStore::Runtime::Junction::Producer::Trait as Producer_Trait;
use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Shared::Need::Fn as Need;
