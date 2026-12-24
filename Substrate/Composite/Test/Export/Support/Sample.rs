//! # Composite::Test::Export::Support::Sample: One valid export declaration.

use Composite::Vocabulary::Export::Export::Struct as Export;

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
