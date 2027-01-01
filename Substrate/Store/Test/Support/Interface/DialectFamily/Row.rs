//! # LibraryStore::Test::Support::Interface::DialectFamily::Row: Row fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Row` fixture.

/// One valid dialect row.
pub fn Fn() -> Dialect::Type {

	let Record = Composite::Vocabulary::Dialect::Dialect::DialectDialect::New(
		"rest.assembly",

		"0.1",

		&["capability", "material"],
	);

	Dialect::From_Dialect::Fn(&Record)
}

use std::path::Path;

use LibraryStore::Interface::Dialect;

use crate::Support::Shared::Scratch::Fn as Scratch;
