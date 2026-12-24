//! # LibraryStore::Test::Schedule::an_interval_runs_and_advances_to_now_plus_seconds: an interval runs and advances to now plus seconds
//!
//! ## Contract
//!
//! - `Fn` pins the `an_interval_runs_and_advances_to_now_plus_seconds` case as authored.

#[test]
fn Fn() {
	let At = Scratch("every");

	Schedule::Write(&At, &[Row("Every", "Every:60", "Every")])
		.expect("write schedule");

	let Now = "2026-12-18T02:00:00Z";

	let Ran = Schedule::Run_Due::Fn(&At, Now).expect("run due");

	assert_eq!(Ran.len(), 1);

	let Rows = Schedule::Read(&At).expect("rows");

	assert_eq!(Rows.len(), 1, "the Every row stays");

	assert_eq!(Rows[0].At, "Every:60@2026-12-18T02:01:00Z");

	assert!(Schedule::Due::Fn(&At, Now).expect("due").is_empty());

	assert_eq!(
		Schedule::Due::Fn(&At, "2026-12-18T02:01:00Z").expect("due").len(),
		1
	);

	let _ = std::fs::remove_file(&At);
}

use std::path::PathBuf;
use LibraryStore::Flow::Schedule;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Flow::Schedule::Row::Fn as Row;
