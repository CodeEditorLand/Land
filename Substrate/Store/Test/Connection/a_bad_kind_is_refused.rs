//! # LibraryStore::Test::Connection::a_bad_kind_is_refused: a bad kind is refused
//!
//! ## Contract
//!
//! - `Fn` pins the `a_bad_kind_is_refused` case as authored.

#[test]
fn Fn() {
	let At = Scratch("kind");

	assert!(
		Connection::Write(
			&At,
			&[Row("Bad", "Tree::Derive", "Key::Collect", "Calls", 1)]
		)
		.is_err()
	);

	let _ = std::fs::remove_file(&At);
}

use std::path::PathBuf;
use LibraryStore::Flow::Connection;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Flow::Connection::Row::Fn as Row;
