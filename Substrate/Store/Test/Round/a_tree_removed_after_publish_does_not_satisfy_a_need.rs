//! # LibraryStore::Test::Round::a_tree_removed_after_publish_does_not_satisfy_a_need: a tree removed after publish does not satisfy a need
//!
//! ## Contract
//!
//! - `Fn` pins the `a_tree_removed_after_publish_does_not_satisfy_a_need` case as authored.

#[test]
fn Fn() {
	let Fixture = Fixture::New("gone");

	LibraryStore::Runtime::Publish::Fn(
		&Fixture.Store(),
		"Rest",
		"Tree",
		&Fixture.Tree(),
		"Server",
	)
	.expect("publishes");

	std::fs::remove_dir_all(Fixture.Root.join("tree")).expect("remove");

	let Readiness =
		LibraryStore::Runtime::Poll::Fn(&Fixture.Store(), &[Need("Rest", "Tree", "")])
			.expect("polls");

	assert!(!Readiness.Ready);

	assert!(
		Readiness.Waiting[0].contains("unreadable"),
		"the refusal must name why, got: {:?}",
		Readiness.Waiting
	);
}

use std::path::Path;
use redb::{ReadableDatabase, ReadableTable};
use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Shared::Need::Fn as Need;
