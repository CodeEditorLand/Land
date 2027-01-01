//! # LibraryStore::Test::Support::Flow::Connection::Row: Row fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Row` fixture.

pub fn Fn(
	ID: &str,

	From: &str,

	To: &str,

	Kind: &str,

	Order: u32,
) -> Connection::Type {
	Connection::Type {
		From: From.to_string(),

		ID: ID.to_string(),

		Kind: Kind.to_string(),

		Order,

		To: To.to_string(),
	}
}

use std::path::PathBuf;

use LibraryStore::Flow::Connection;

use crate::Support::Shared::Scratch::Fn as Scratch;
