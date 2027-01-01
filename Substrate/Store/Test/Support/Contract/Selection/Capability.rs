//! # LibraryStore::Test::Support::Contract::Selection::Capability: Capability fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Capability` fixture.

/// One capability fixture row.
pub fn Fn(ID: &str, Tree: &str) -> LibraryStore::Contract::Capability::Type {
	LibraryStore::Contract::Capability::Type {
		Compiled: false,

		Feature: String::new(),

		ID: String::from(ID),

		Provided_By: String::from("Fixture"),

		Tokens: Vec::new(),

		Tree: String::from(Tree),
	}
}
