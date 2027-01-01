//! # LibraryStore::Test::Support::Interface::ExportFamily::Row: Row fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Row` fixture.

/// One valid export row.
pub fn Fn() -> Export::Type {

	let Record = Composite::Vocabulary::Export::Export::ExportExport::New(
		"Rest/transform",

		"Rest",

		"rest.assembly",

		"capability",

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

use std::path::Path;

use LibraryStore::Interface::Export;

use crate::Support::Shared::Scratch::Fn as Scratch;
