//! # LibraryStore::Test::Round::a_record_carries_a_repo_relative_address: a record carries a repo relative address
//!
//! ## Contract
//!
//! - `Fn` pins the `a_record_carries_a_repo_relative_address` case as authored.

use std::path::Path;
use redb::{ReadableDatabase, ReadableTable};
use crate::Support::Shared::Fixture::Struct as Fixture;

#[test]
fn Fn() {
	let Fixture = Fixture::New("relative");

	let Published = LibraryStore::Runtime::Publish::Fn(
		&Fixture.Store(),
		"Rest",
		"Tree",
		&Fixture.Tree(),
		"Server",
	)
	.expect("publishes");

	// The address the producer passed was absolute; the record stores it
	// relative to the Land root, because a consumer does not run where the
	// producer ran.
	assert_eq!(Published.At, "tree");

	let Held = LibraryStore::Runtime::Ask::Fn(&Fixture.Store()).expect("asks");

	assert_eq!(Held[0].At, "tree");
}
