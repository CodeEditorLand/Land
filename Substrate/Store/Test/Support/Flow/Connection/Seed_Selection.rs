//! # LibraryStore::Test::Support::Flow::Connection::Seed_Selection: Seed Selection fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Seed_Selection` fixture.

pub fn Fn(At:&std::path::Path) {

	LibraryStore::Contract::Capability::Write(
		At,

		&LibraryStore::Contract::Capability::Defaults(),
	)
	.expect("capabilities");

	LibraryStore::Contract::Composition::Write(
		At,

		&LibraryStore::Contract::Composition::Defaults(),
	)
	.expect("compositions");

	LibraryStore::Contract::Selection::Write(
		At,

		&LibraryStore::Contract::Selection::Defaults(),
	)
	.expect("selection");
}

use std::path::PathBuf;

use LibraryStore::Flow::Connection;

use crate::Support::Shared::Scratch::Fn as Scratch;
