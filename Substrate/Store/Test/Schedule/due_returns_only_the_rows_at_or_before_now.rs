//! # LibraryStore::Test::Schedule::due_returns_only_the_rows_at_or_before_now: due returns only the rows at or before now
//!
//! ## Contract
//!
//! - `Fn` pins the `due_returns_only_the_rows_at_or_before_now` case as authored.

use std::path::PathBuf;
use LibraryStore::Flow::Schedule;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Flow::Schedule::Row::Fn as Row;

#[test]
fn Fn() {
	let At = Scratch("due");

	Schedule::Write(
		&At,
		&[
			Row("Later", "2099-01-01T00:00:00Z", "Once"),
			Row("Now", "2026-12-18T02:00:00Z", "Once"),
		],
	)
	.expect("write schedules");

	let Due = Schedule::Due::Fn(&At, "2026-12-18T02:00:00Z").expect("due");

	let IDs:Vec<&str> = Due.iter().map(|Each| Each.ID.as_str()).collect();

	assert_eq!(IDs, vec!["Now"]);

	let _ = std::fs::remove_file(&At);
}
