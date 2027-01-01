//! # LibraryStore::Test::Support::Projection::Listener::Row: Row fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Row` fixture.

pub fn Fn(ID: &str, Table: &str) -> Listener::Type {
	Listener::Type {
		ID: ID.to_string(),

		Table: Table.to_string(),

		View: "HostEntries.md".to_string(),

		Where: String::new(),
	}
}

use std::path::PathBuf;

use LibraryStore::Projection::Listener;

use crate::Support::Shared::Scratch::Fn as Scratch;
