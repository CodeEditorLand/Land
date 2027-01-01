//! # Composite::Test::Export::Support::Sample: One valid export declaration.

pub fn Fn() -> Export {

	Export::New(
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
	)
}

use Composite::Vocabulary::Export::Export::ExportExport as Export;
