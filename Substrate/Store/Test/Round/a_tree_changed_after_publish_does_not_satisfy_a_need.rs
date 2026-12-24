//! # LibraryStore::Test::Round::a_tree_changed_after_publish_does_not_satisfy_a_need: a tree changed after publish does not satisfy a need
//!
//! ## Contract
//!
//! - `Fn` pins the `a_tree_changed_after_publish_does_not_satisfy_a_need` case as authored.

use std::path::Path;
use redb::{ReadableDatabase, ReadableTable};
use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Shared::Need::Fn as Need;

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

	// A killed build leaves a half-written tree while the record still names
	// the previous digest: the bytes are what must be checked, not the record's
	// existence.
	std::fs::write(Fixture.Root.join("tree").join("one.js"), "changed")
		.expect("file");

	let Readiness = LibraryStore::Runtime::Poll::Fn(
		&Fixture.Store(),
		&[Need("Rest", "Tree", "Server")],
	)
	.expect("polls");

	assert!(
		!Readiness.Ready,
		"changed bytes must not satisfy the need: {Readiness:?}"
	);

	assert_eq!(Readiness.Waiting.len(), 1);

	assert!(
		Readiness.Waiting[0].contains("digest mismatch"),
		"the refusal must name the mismatch, got: {:?}",
		Readiness.Waiting
	);

	// Republishing restores the claim: the record is a derivation of the bytes,
	// so the fix is to re-derive, not to patch the record.
	LibraryStore::Runtime::Publish::Fn(
		&Fixture.Store(),
		"Rest",
		"Tree",
		&Fixture.Tree(),
		"Server",
	)
	.expect("republishes");

	let Again = LibraryStore::Runtime::Poll::Fn(
		&Fixture.Store(),
		&[Need("Rest", "Tree", "Server")],
	)
	.expect("polls");

	assert!(Again.Ready, "republished bytes must satisfy the need: {Again:?}");
}
