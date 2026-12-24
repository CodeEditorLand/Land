//! # LibraryStore::Test::Connection::a_self_edge_is_refused: a self edge is refused
//!
//! ## Contract
//!
//! - `Fn` pins the `a_self_edge_is_refused` case as authored.

#[test]
fn Fn() {
	let At = Scratch("self");

	assert!(
		Connection::Write(
			&At,
			&[Row("Loop", "Tree::Derive", "Tree::Derive", "Compose", 1)]
		)
		.is_err()
	);

	let _ = std::fs::remove_file(&At);
}

use std::path::PathBuf;
use LibraryStore::Flow::Connection;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Flow::Connection::Row::Fn as Row;
