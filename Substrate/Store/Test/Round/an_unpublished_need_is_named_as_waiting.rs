//! # LibraryStore::Test::Round::an_unpublished_need_is_named_as_waiting: an unpublished need is named as waiting
//!
//! ## Contract
//!
//! - `Fn` pins the `an_unpublished_need_is_named_as_waiting` case as authored.

use std::path::Path;
use redb::{ReadableDatabase, ReadableTable};
use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Shared::Need::Fn as Need;

#[test]
fn Fn() {
	let Fixture = Fixture::New("waiting");

	LibraryStore::Runtime::Publish::Fn(
		&Fixture.Store(),
		"Rest",
		"Tree",
		&Fixture.Tree(),
		"Server",
	)
	.expect("publishes");

	let Readiness = LibraryStore::Runtime::Poll::Fn(
		&Fixture.Store(),
		&[Need("Rest", "Tree", ""), Need("Sky", "Pages", "")],
	)
	.expect("polls");

	assert!(!Readiness.Ready);

	// The one that exists is not waiting; the one that does not is named.
	assert_eq!(Readiness.Waiting, vec![String::from("Sky/Pages")]);
}
