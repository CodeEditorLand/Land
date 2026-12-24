//! # LibraryStore::Test::Round::a_published_artefact_satisfies_a_need: a published artefact satisfies a need
//!
//! ## Contract
//!
//! - `Fn` pins the `a_published_artefact_satisfies_a_need` case as authored.

#[test]
fn Fn() {
	let Fixture = Fixture::New("satisfies");

	let Published = LibraryStore::Runtime::Publish::Fn(
		&Fixture.Store(),
		"Rest",
		"Tree",
		&Fixture.Tree(),
		"Server",
	)
	.expect("publishes");

	assert_eq!(Published.Element, "Rest");

	assert_eq!(Published.Digest.len(), 64, "sha-256 as hex");

	// The consumer's side of the same sentence.
	let Readiness =
		LibraryStore::Runtime::Poll::Fn(&Fixture.Store(), &[Need("Rest", "Tree", "")])
			.expect("polls");

	assert!(
		Readiness.Ready,
		"the artefact that was just published: {Readiness:?}"
	);

	assert_eq!(Readiness.Published, 1);

	assert!(Readiness.Waiting.is_empty());
}

use std::path::Path;
use redb::{ReadableDatabase, ReadableTable};
use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Shared::Need::Fn as Need;
