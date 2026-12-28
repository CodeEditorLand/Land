//! # Composite::Test::Closure::Support::Manifest

pub fn Fn() -> String {

	std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
		.expect("Composite Cargo.toml")
}

use Composite::Vocabulary::Catalogue;
