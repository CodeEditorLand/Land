//! # LibraryStore::Test::Support::Flow::Schedule::Row: Row fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Row` fixture.

pub fn Fn(ID: &str, At: &str, Repeat: &str) -> Schedule::Type {
	Schedule::Type {
		At: At.to_string(),

		ID: ID.to_string(),

		Kind: "Reducer".to_string(),

		Repeat: Repeat.to_string(),

		Target: "Key::Collect".to_string(),
	}
}

use std::path::PathBuf;

use LibraryStore::Flow::Schedule;

use crate::Support::Shared::Scratch::Fn as Scratch;
