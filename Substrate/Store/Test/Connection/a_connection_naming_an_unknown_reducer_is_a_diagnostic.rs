//! # LibraryStore::Test::Connection::a_connection_naming_an_unknown_reducer_is_a_diagnostic: a connection naming an unknown reducer is a diagnostic
//!
//! ## Contract
//!
//! - `Fn` pins the `a_connection_naming_an_unknown_reducer_is_a_diagnostic` case as authored.

#[test]
fn Fn() {
	let At = Scratch("unknown");

	Connection::Write(
		&At,
		&[Row("Ghost", "Freeze::Run", "Ghost::Reducer", "Compose", 1)],
	)
	.expect("write connection");

	Seed_Selection(&At);

	let Diagnostics = LibraryStore::Build::Check::Run::Fn(&At).expect("check run");

	assert!(
		Diagnostics
			.iter()
			.any(|Each| Each.Check == "Every_Connection_Names_A_Reducer"),
		"unknown reducer is reported"
	);

	let _ = std::fs::remove_file(&At);
}

use std::path::PathBuf;
use LibraryStore::Flow::Connection;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Flow::Connection::Row::Fn as Row;
use crate::Support::Flow::Connection::Seed_Selection::Fn as Seed_Selection;
