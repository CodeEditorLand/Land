//! # Store::Schedule test: timed triggers are rows, due rows run once

use std::path::PathBuf;

use Store::Schedule;

fn Scratch(Name:&str) -> PathBuf {
	let At = std::env::temp_dir().join(format!(
		"land-store-schedule-{Name}-{}.redb",
		std::process::id()
	));

	let _ = std::fs::remove_file(&At);

	At
}

fn Row(Id:&str, At:&str, Repeat:&str) -> Schedule::Type {
	Schedule::Type {
		Id: Id.to_string(),
		At: At.to_string(),
		Target: "Keys::Collect".to_string(),
		Kind: "Reducer".to_string(),
		Repeat: Repeat.to_string(),
	}
}

#[test]
fn due_returns_only_the_rows_at_or_before_now() {
	let At = Scratch("due");

	Schedule::Write(
		&At,
		&[
			Row("Later", "2099-01-01T00:00:00Z", "Once"),
			Row("Now", "2026-12-18T02:00:00Z", "Once"),
		],
	)
	.expect("write schedules");

	let Due = Schedule::Due(&At, "2026-12-18T02:00:00Z").expect("due");

	let Ids:Vec<&str> = Due.iter().map(|Each| Each.Id.as_str()).collect();

	assert_eq!(Ids, vec!["Now"]);

	let _ = std::fs::remove_file(&At);
}

#[test]
fn run_due_runs_a_once_reducer_and_removes_the_row() {
	let At = Scratch("run");

	Schedule::Write(
		&At,
		&[Row("Once", "2026-12-18T02:00:00Z", "Once")],
	)
	.expect("write schedule");

	let Ran = Schedule::Run_Due(&At, "2026-12-18T02:00:00Z").expect("run due");

	assert_eq!(Ran.len(), 1);

	assert_eq!(Ran[0].0, "Once");

	let Remaining = Schedule::Read(&At).expect("remaining");

	assert!(Remaining.is_empty(), "the Once row was removed");

	let Keys = Store::Keys::Read(&At).expect("keys");

	assert!(!Keys.is_empty(), "the reducer ran");

	let _ = std::fs::remove_file(&At);
}

#[test]
fn a_bad_kind_is_refused() {
	let At = Scratch("refuse");

	let mut Bad = Row("Bad", "2026-12-18T02:00:00Z", "Once");

	Bad.Kind = "Query".to_string();

	assert!(Schedule::Write(&At, &[Bad]).is_err());

	let _ = std::fs::remove_file(&At);
}
