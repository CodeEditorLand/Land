//! # LibraryStore::Test::Schedule::a_bad_kind_is_refused: a bad kind is refused
//!
//! ## Contract
//!
//! - `Fn` pins the `a_bad_kind_is_refused` case as authored.

use std::path::PathBuf;
use LibraryStore::Flow::Schedule;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Flow::Schedule::Row::Fn as Row;

#[test]
fn Fn() {
	let At = Scratch("refuse");

	let mut Bad = Row("Bad", "2026-12-18T02:00:00Z", "Once");

	Bad.Kind = "Query".to_string();

	assert!(Schedule::Write(&At, &[Bad]).is_err());

	let _ = std::fs::remove_file(&At);
}
