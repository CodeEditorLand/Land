//! # LibraryStore::Test::Round::the_same_bytes_hash_the_same_wherever_they_sit: the same bytes hash the same wherever they sit
//!
//! ## Contract
//!
//! - `Fn` pins the `the_same_bytes_hash_the_same_wherever_they_sit` case as
//!   authored.

#[test]
fn Fn() {

	// A digest that depended on the location would make two identical trees
	// look different, and every consumer would be right to refuse the second.
	assert_eq!(
		LibraryStore::Runtime::Publish::Digest::Fn(Path::new(
			&Fixture::New("same-a").Tree()
		))
		.expect("a"),

		LibraryStore::Runtime::Publish::Digest::Fn(Path::new(
			&Fixture::New("same-b").Tree()
		))
		.expect("b")
	);
}

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable};

use crate::Support::Shared::Fixture::Struct as Fixture;
