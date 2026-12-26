//! # LibraryStore::Test::Support::Flow::Cascade::Seed: Seed fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Seed` fixture.

pub fn Fn(At:&std::path::Path) {

	LibraryStore::Flow::Reducer::Write(
		At,

		&[
			Reducer_Row("Tree::Derive", "Reduce", &["Tree"]),

			Reducer_Row("Key::Collect", "Derive", &["Keys"]),
		],
	)
	.expect("write reducers");
}

use LibraryStore::Flow::Connection;

use super::Reducer_Row::Fn as Reducer_Row;
