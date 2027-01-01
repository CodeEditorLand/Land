//! # LibraryStore::Test::Support::Interface::Export::Step: Step fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Step` fixture.

/// One valid step row.
pub fn Fn() -> LibraryStore::Workflow::Step::Type {
	LibraryStore::Workflow::Step::Type {
		Command: String::from("store export"),

		Digest: String::from("abc123"),

		Gate: String::from("cargo test -p Store"),

		ID: String::from("Procedure/Export/derive"),

		Input: String::from("tree"),

		Outcome: String::from("Ran"),

		Procedure: String::from("Procedure/Export"),

		Profile: String::from("Headless"),

		Receipt: String::from("r1"),
	}
}

use crate::Support::Shared::Fixture::SharedFixture as Fixture;
