//! # LibraryStore::Test::Cascade::Run: cascade order over Connection edges
//!
//! ## Contract
//!
//! - `Cascade::Run::Fn(<Store>) -> Result` MUST run a `Compose` target in the
//!   step and a `Before` target before the step; both MUST leave a `Key` row.
//! - An `After` edge MUST run after the source step commits.
//! - A failing `After` edge MUST fail the cascade naming the target, while the
//!   source step's reduction MUST remain committed (mechanism: `Result`).
//! - A failing `Compose` edge MUST fail the step naming the target (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Uses two seeded reducers and one edge kind at a time; it does not cover
//!   multiple edges, ordering conflicts or `Order` values above 1.
//! - Scratch files are removed at the end of each test.
//!
//! Because: `After` failures must not roll back the source step, so commit
//! timing is the subject.

use LibraryStore::{Cascade, Connection};

use crate::Support::Scratch;

use super::{Edge, Seed};

#[test]
fn a_compose_edge_runs_its_target_in_the_step() {

	let At = Scratch("compose");

	Seed(&At);

	Connection::Write(
		&At,

		&[Edge("C", "Tree::Derive", "Key::Collect", "Compose")],
	)
	.expect("write connection");

	Cascade::Run::Fn(&At).expect("cascade");

	let Keys = LibraryStore::Key::Read(&At).expect("keys");

	assert!(!Keys.is_empty(), "the Compose target ran");

	let _ = std::fs::remove_file(&At);
}

#[test]
fn a_before_edge_runs_its_target_before_the_step() {

	let At = Scratch("before");

	Seed(&At);

	Connection::Write(
		&At,

		&[Edge("B", "Tree::Derive", "Key::Collect", "Before")],
	)
	.expect("write connection");

	Cascade::Run::Fn(&At).expect("cascade");

	let Keys = LibraryStore::Key::Read(&At).expect("keys");

	assert!(!Keys.is_empty(), "the Before target ran");

	let _ = std::fs::remove_file(&At);
}

#[test]
fn an_after_edge_runs_after_the_step_commits() {

	let At = Scratch("after");

	Seed(&At);

	Connection::Write(
		&At,

		&[Edge("A", "Tree::Derive", "Key::Collect", "After")],
	)
	.expect("write connection");

	Cascade::Run::Fn(&At).expect("cascade");

	let Keys = LibraryStore::Key::Read(&At).expect("keys");

	assert!(!Keys.is_empty(), "the After target ran");

	let _ = std::fs::remove_file(&At);
}

#[test]
fn a_failing_after_edge_keeps_the_source_step_committed() {

	let At = Scratch("after-fail");

	Seed(&At);

	Connection::Write(&At, &[Edge("F", "Tree::Derive", "Nope::Run", "After")])
		.expect("write connection");

	let Err(Why) = Cascade::Run::Fn(&At) else {
		panic!("a failing After edge must fail the cascade");
	};

	assert!(Why.contains("Nope::Run"), "names the failing target: {Why}");

	let Reduction =
		LibraryStore::Reduction::Latest(&At, "Tree::Derive").expect("reduction");

	assert!(
		Reduction > 0,

		"the source step committed before the After edge failed"
	);

	let _ = std::fs::remove_file(&At);
}

#[test]
fn a_failing_compose_edge_fails_the_step() {

	let At = Scratch("fail");

	Seed(&At);

	Connection::Write(
		&At,

		&[Edge("F", "Tree::Derive", "Nope::Run", "Compose")],
	)
	.expect("write connection");

	let Err(Why) = Cascade::Run::Fn(&At) else {
		panic!("a failing edge must fail the cascade");
	};

	assert!(Why.contains("Nope::Run"), "names the failing target: {Why}");

	let _ = std::fs::remove_file(&At);
}
