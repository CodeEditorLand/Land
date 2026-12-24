//! # LibraryStore::Test::Connection::a_connection_cycle_is_a_diagnostic: a connection cycle is a diagnostic
//!
//! ## Contract
//!
//! - `Fn` pins the `a_connection_cycle_is_a_diagnostic` case as authored.

#[test]
fn Fn() {
	let At = Scratch("cycle");

	Connection::Write(
		&At,
		&[
			Row("A", "Freeze::Run", "Lock::Write", "After", 1),
			Row("B", "Lock::Write", "Freeze::Run", "After", 2),
		],
	)
	.expect("write connection");

	Seed_Selection(&At);

	let Diagnostics = LibraryStore::Build::Check::Run::Fn(&At).expect("check run");

	assert!(
		Diagnostics.iter().any(|Each| Each.Check == "Connection_Acyclic"),
		"cycle is reported"
	);

	let _ = std::fs::remove_file(&At);
}

use std::path::PathBuf;
use LibraryStore::Flow::Connection;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Flow::Connection::Row::Fn as Row;
use crate::Support::Flow::Connection::Seed_Selection::Fn as Seed_Selection;
