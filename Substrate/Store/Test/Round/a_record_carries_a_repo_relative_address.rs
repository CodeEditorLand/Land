//! # LibraryStore::Test::Round::a_record_carries_a_repo_relative_address: a record carries a repo relative address
//!
//! ## Contract
//!
//! - `Fn` pins the `a_record_carries_a_repo_relative_address` case as authored.

#[test]
fn Fn() {

	let Fixture = Fixture::New("relative");

	// The address the producer passed was absolute; the record stores it
	// relative to the Land root, because a consumer does not run where the
	// producer ran.
	assert_eq!(
		LibraryStore::Runtime::Publish::Fn(
			&Fixture.Store(),

			"Rest",

			"Tree",

			&Fixture.Tree(),

			"Server",
		)
		.expect("publishes")
		.At,

		"tree"
	);

	assert_eq!(
		LibraryStore::Runtime::Ask::Fn(&Fixture.Store()).expect("asks")[0].At,

		"tree"
	);
}

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable};

use crate::Support::Shared::Fixture::Struct as Fixture;
