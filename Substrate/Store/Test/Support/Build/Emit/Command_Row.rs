//! # LibraryStore::Test::Support::Build::Emit::Command_Row: Command Row fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Command_Row` fixture.

pub fn Fn(ID: &str) -> LibraryStore::Contract::Command::Type {
	LibraryStore::Contract::Command::Type {
		ID: String::from(ID),

		Module: String::from("Test"),

		Line: Some(1),

		SourceSHA256: None,

		Side: String::from("both"),

		Derivation: String::from("test"),
	}
}

use LibraryStore::{
	Build::Emit,
	Contract::{
		Capability::Type as Capability,
		Composition::Type as Composition,
	},
	Flow::Rail::Type as Rail,
	Projection::Subscription::Type as Subscription,
};
