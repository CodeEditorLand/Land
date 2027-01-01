//! # LibraryStore::Test::Support::Flow::Hook::Row: Row fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Row` fixture.

pub fn Fn(ID: &str, Order: u32) -> Hook::Type {
	Hook::Type {
		Event: "Write".to_string(),

		ID: ID.to_string(),

		Module: "Store".to_string(),

		Order,

		Phase: "After".to_string(),

		Reducer: "Key::Collect".to_string(),

		Table: "Host_Entry".to_string(),
	}
}

use std::path::PathBuf;

use LibraryStore::Flow::Hook;

use crate::Support::Shared::Scratch::Fn as Scratch;
