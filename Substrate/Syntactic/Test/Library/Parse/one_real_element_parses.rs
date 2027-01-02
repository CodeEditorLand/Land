//! # Syntactic::Test::Library::one_real_element_parses: one real element parses

#[test]
fn Fn() {
	// Point the parsers at a real Element's own source: Rest is a Rust
	// Element, and its `Source/` is the tree every consumer reads.
	let Root = Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("..")
		.join("..")
		.join("Element")
		.join("Rest")
		.join("Source");

	let mut Files = Vec::new();

	Walk(&Root, &mut Files);

	Files.sort();

	assert!(!Files.is_empty(), "no Rust files under {}", Root.display());

	let mut Item = 0usize;

	let mut Imports = 0usize;

	for Each in &Files {
		let Summary = Syntactic::Fn::Fn(Each)
			.unwrap_or_else(|Why| panic!("{}: {Why:?}", Each.display()));

		assert_eq!(Summary.Body.Language, "Rust");

		Item += Summary.Body.Items.len();

		Imports += Summary.Body.Imports.len();
	}

	assert!(Item > 0, "a real Element declares items");

	assert!(Imports > 0, "a real Element imports modules");
}

use std::path::Path;

use crate::Support::Walk::Fn as Walk;
