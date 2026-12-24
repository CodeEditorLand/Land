//! # LibraryStore::Test::Support::Interface::ExportDialectCheck::Export_Row: Export Row fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Export_Row` fixture.

use std::path::Path;
use LibraryStore::Build::Check;
use LibraryStore::Interface::Dialect;
use LibraryStore::Interface::Export;
use crate::Support::Shared::Scratch::Fn as Scratch;

/// One export row for the named dialect and operation.
pub fn Fn(ID:&str, Dialect:&str, Operation:&str) -> Export::Type {
	let Record = Composite::Vocabulary::Export::Export::Struct::New(
		ID,
		"Rest",
		Dialect,
		Operation,
		"Composite/Assembly",
		"0.0.1",
		&[],
		&[],
		&["filesystem"],
		&["transform"],
		"Element/Rest/Configuration/Source/Assembly.rs",
	);

	Export::From_Export::Fn(&Record)
}
