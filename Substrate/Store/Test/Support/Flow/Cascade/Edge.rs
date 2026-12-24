//! # LibraryStore::Test::Support::Flow::Cascade::Edge: Edge fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Edge` fixture.

use LibraryStore::Flow::Connection;

pub fn Fn(ID:&str, From:&str, To:&str, Kind:&str) -> Connection::Type {
	Connection::Type {
		From:From.to_string(),

		ID:ID.to_string(),

		Kind:Kind.to_string(),

		Order:1,

		To:To.to_string(),
	}
}
