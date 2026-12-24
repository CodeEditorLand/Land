//! # LibraryStore::Test::Connection::follow_runs_compose_and_after_edges_in_order: follow runs compose and after edges in order
//!
//! ## Contract
//!
//! - `Fn` pins the `follow_runs_compose_and_after_edges_in_order` case as authored.

use std::path::PathBuf;
use LibraryStore::Flow::Connection;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Flow::Connection::Row::Fn as Row;

#[test]
fn Fn() {
	let At = Scratch("follow");

	Connection::Write(
		&At,
		&[
			Row("A", "Freeze::Run", "Key::Collect", "Compose", 1),
			Row("B", "Freeze::Run", "Check::Run", "Before", 2),
		],
	)
	.expect("write connections");

	let Ran = Connection::Follow::Fn(&At, "Freeze::Run").expect("follow");

	assert_eq!(Ran.len(), 1);

	assert_eq!(Ran[0].0, "A");

	let Keys = LibraryStore::Inventory::Key::Read(&At).expect("keys");

	assert!(!Keys.is_empty(), "the Compose target ran");

	let Before =
		Connection::Of_Kind::Fn(&At, "Freeze::Run", "Before").expect("before");

	assert_eq!(Before.len(), 1);

	let _ = std::fs::remove_file(&At);
}
