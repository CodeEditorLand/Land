//! # LibraryStore::Test::Junction::a_published_artefact_closes_its_junction: a published artefact closes its junction
//!
//! ## Contract
//!
//! - `Fn` pins the `a_published_artefact_closes_its_junction` case as authored.

use std::{cell::Cell, path::Path};
use LibraryStore::Runtime::Junction::{self, Producer, State};
use LibraryStore::Runtime::Junction::Producer::Trait as Producer_Trait;
use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Shared::Need::Fn as Need;

#[test]
fn Fn() {
	let Fixture = Fixture::New("closed");

	LibraryStore::Runtime::Publish::Fn(
		&Fixture.Store(),
		"Rest",
		"Tree",
		&Fixture.Tree(),
		"Server",
	)
	.expect("publishes");

	let One = Junction::Fn(&Fixture.Store(), &Need("Rest", "Tree", ""))
		.expect("resolves");

	assert_eq!(One.State, State::Enum::Closed);

	assert_eq!(One.At.as_deref(), Some("tree"));

	assert_eq!(One.Digest.as_ref().map(String::len), Some(64));

	assert!(One.Why.is_none());
}
