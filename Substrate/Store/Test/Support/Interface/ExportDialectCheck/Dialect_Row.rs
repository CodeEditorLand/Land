//! # LibraryStore::Test::Support::Interface::ExportDialectCheck::Dialect_Row: Dialect Row fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Dialect_Row` fixture.

use std::path::Path;
use LibraryStore::Build::Check;
use LibraryStore::Interface::Dialect;
use LibraryStore::Interface::Export;
use crate::Support::Shared::Scratch::Fn as Scratch;

/// One valid dialect row.
pub fn Fn() -> Dialect::Type {
	let Record = Composite::Vocabulary::Dialect::Dialect::Struct::New(
		"rest.assembly",
		"0.1",
		&["capability", "material"],
	);

	Dialect::From_Dialect::Fn(&Record)
}
