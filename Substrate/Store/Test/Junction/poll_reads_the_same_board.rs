//! # LibraryStore::Test::Junction::poll_reads_the_same_board: poll reads the same board
//!
//! ## Contract
//!
//! - `Fn` pins the `poll_reads_the_same_board` case as authored.

use std::{cell::Cell, path::Path};
use LibraryStore::Runtime::Junction::{self, Producer, State};
use LibraryStore::Runtime::Junction::Producer::Trait as Producer_Trait;
use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Shared::Need::Fn as Need;

#[test]
fn Fn() {
	let Fixture = Fixture::New("poll");

	LibraryStore::Runtime::Publish::Fn(
		&Fixture.Store(),
		"Rest",
		"Tree",
		&Fixture.Tree(),
		"Server",
	)
	.expect("publishes");

	let Ready =
		LibraryStore::Runtime::Poll::Fn(&Fixture.Store(), &[Need("Rest", "Tree", "")])
			.expect("polls");

	assert!(Ready.Ready);

	assert_eq!(Ready.Published, 1);

	std::fs::write(Fixture.Root.join("tree").join("one.js"), "changed")
		.expect("file");

	let Stale = LibraryStore::Runtime::Poll::Fn(
		&Fixture.Store(),
		&[Need("Rest", "Tree", "Server")],
	)
	.expect("polls");

	assert!(!Stale.Ready);

	assert!(
		Stale.Waiting[0].contains("digest mismatch"),
		"the refusal must name the mismatch, got: {:?}",
		Stale.Waiting
	);
}
