//! # LibraryStore::Test::Support::Interface::ExportDialectCheck::Seed_Selection: Seed Selection fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Seed_Selection` fixture.

use std::path::Path;
use LibraryStore::Build::Check;
use LibraryStore::Interface::Dialect;
use LibraryStore::Interface::Export;
use crate::Support::Shared::Scratch::Fn as Scratch;

/// The active selection `Check::Run` reads.
pub fn Fn(At:&Path) {
	LibraryStore::Contract::Capability::Write(At, &LibraryStore::Contract::Capability::Defaults())
		.expect("capabilities");

	LibraryStore::Contract::Composition::Write(
		At,
		&LibraryStore::Contract::Composition::Defaults(),
	)
	.expect("compositions");

	LibraryStore::Contract::Selection::Write(At, &LibraryStore::Contract::Selection::Defaults())
		.expect("selection");
}
