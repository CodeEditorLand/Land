//! # LibraryStore::Test::Support::Lifecycle::State::Start: Start fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Start` fixture.

pub fn Fn() -> State::Type {
	State::Type {
		ContentDigest: String::from("d0"),

		Dirty: false,

		Encoding: String::from("utf8"),

		Family: String::from("Document"),

		ID: String::from("file:///test/a.txt"),

		LanguageID: String::from("plaintext"),

		Orphaned: false,

		Readonly: false,

		Version: 1,
	}
}

use std::path::Path;

use LibraryStore::Lifecycle::State;

use crate::Support::Shared::Scratch::Fn as Scratch;
