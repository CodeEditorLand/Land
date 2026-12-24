//! # LibraryStore::Test::Connection::edges_returns_outgoing_edges_in_order: edges returns outgoing edges in order
//!
//! ## Contract
//!
//! - `Fn` pins the `edges_returns_outgoing_edges_in_order` case as authored.

use std::path::PathBuf;
use LibraryStore::Flow::Connection;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Flow::Connection::Row::Fn as Row;

#[test]
fn Fn() {
	let At = Scratch("edges");

	Connection::Write(
		&At,
		&[
			Row("B", "Tree::Derive", "Key::Collect", "After", 2),
			Row("A", "Tree::Derive", "Check::Run", "After", 1),
			Row("Other", "Cascade::Run", "Check::Run", "Compose", 1),
		],
	)
	.expect("write connections");

	let Edges = Connection::Edges::Fn(&At, "Tree::Derive").expect("edges");

	let IDs:Vec<&str> = Edges.iter().map(|Each| Each.ID.as_str()).collect();

	assert_eq!(IDs, vec!["A", "B"]);

	let _ = std::fs::remove_file(&At);
}
