//! # LibraryStore::Test::Support::Inventory::S2Query::Decl: Decl fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Decl` fixture.

pub fn Fn(Module: &str, Name: &str) -> Schema::Type {
	Schema::Type {
		Derivation: String::from("test"),

		Extends: Vec::new(),

		Holes: Vec::new(),

		ID: format!("{Module}#{Name}"),

		Kind: String::from("interface"),

		Line: Some(1),

		Members: Vec::new(),

		Module: String::from(Module),

		Name: String::from(Name),

		Side: String::from("browser"),

		SourceSHA256: None,
	}
}

use LibraryStore::{Contract::Schema, Inventory::S2};

use crate::Support::Shared::Scratch::Fn as Scratch;
