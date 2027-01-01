//! # LibraryStore::Test::Support::Flow::Cascade::Reducer_Row: Reducer Row fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Reducer_Row` fixture.

pub fn Fn(
	ID: &str,

	Kind: &str,

	Writes: &[&str],
) -> LibraryStore::Flow::Reducer::Type {
	LibraryStore::Flow::Reducer::Type {
		Element: "Store".to_string(),

		ID: ID.to_string(),

		Kind: Kind.to_string(),

		Lifecycle: String::new(),

		Reads: vec![],

		Writes: Writes.iter().map(|Each| Each.to_string()).collect(),
	}
}

use LibraryStore::Flow::Connection;
