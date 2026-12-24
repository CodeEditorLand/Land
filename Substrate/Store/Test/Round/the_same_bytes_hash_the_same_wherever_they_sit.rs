//! # LibraryStore::Test::Round::the_same_bytes_hash_the_same_wherever_they_sit: the same bytes hash the same wherever they sit
//!
//! ## Contract
//!
//! - `Fn` pins the `the_same_bytes_hash_the_same_wherever_they_sit` case as authored.

#[test]
fn Fn() {
	let One = Fixture::New("same-a");

	let Two = Fixture::New("same-b");

	let A = LibraryStore::Runtime::Publish::Digest::Fn(Path::new(&One.Tree())).expect("a");

	let B = LibraryStore::Runtime::Publish::Digest::Fn(Path::new(&Two.Tree())).expect("b");

	// A digest that depended on the location would make two identical trees
	// look different, and every consumer would be right to refuse the second.
	assert_eq!(A, B);
}

use std::path::Path;
use redb::{ReadableDatabase, ReadableTable};
use crate::Support::Shared::Fixture::Struct as Fixture;
