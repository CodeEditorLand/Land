//! # Composite::Test::Closure::Support::Manifest

use Composite::Vocabulary::Catalogue;

pub fn Fn() -> String {
	std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
		.expect("Composite Cargo.toml")
}
