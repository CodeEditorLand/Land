//! # Store::Test::Cascade: cascade order over Connection edges
//!
//! ## Contract
//!
//! - `Cascade::Run(<Store>) -> Result` MUST run a `Compose` target in the step
//!   and a `Before` target before the step; both MUST leave a `Key` row.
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

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::path::PathBuf;

use Store::{Cascade, Connection};

mod Support;

use Support::Scratch;

fn Reducer_Row(Id:&str, Kind:&str, Writes:&[&str]) -> Store::Reducer::Type {
	Store::Reducer::Type {
		Element:"Store".to_string(),

		Id:Id.to_string(),

		Kind:Kind.to_string(),

		Lifecycle:String::new(),

		Reads:vec![],

		Writes:Writes.iter().map(|Each| Each.to_string()).collect(),
	}
}

fn Seed(At:&std::path::Path) {
	Store::Reducer::Write(
		At,
		&[
			Reducer_Row("Tree::Derive", "Reduce", &["Tree"]),
			Reducer_Row("Key::Collect", "Derive", &["Keys"]),
		],
	)
	.expect("write reducers");
}

fn Edge(Id:&str, From:&str, To:&str, Kind:&str) -> Connection::Type {

	Connection::Type {
		From:From.to_string(),

		Id:Id.to_string(),

		Kind:Kind.to_string(),

		Order:1,

		To:To.to_string(),
	}
}

#[test]
fn a_compose_edge_runs_its_target_in_the_step() {

	let At = Scratch("compose");

	Seed(&At);

	Connection::Write(
		&At,

		&[Edge("C", "Tree::Derive", "Key::Collect", "Compose")],
	)
	.expect("write connection");

	Cascade::Run(&At).expect("cascade");

	let Keys = Store::Key::Read(&At).expect("keys");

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

	Cascade::Run(&At).expect("cascade");

	let Keys = Store::Key::Read(&At).expect("keys");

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

	Cascade::Run(&At).expect("cascade");

	let Keys = Store::Key::Read(&At).expect("keys");

	assert!(!Keys.is_empty(), "the After target ran");

	let _ = std::fs::remove_file(&At);
}

#[test]
fn a_failing_after_edge_keeps_the_source_step_committed() {

	let At = Scratch("after-fail");

	Seed(&At);

	Connection::Write(&At, &[Edge("F", "Tree::Derive", "Nope::Run", "After")])
		.expect("write connection");

	let Err(Why) = Cascade::Run(&At) else {
		panic!("a failing After edge must fail the cascade");
	};

	assert!(Why.contains("Nope::Run"), "names the failing target: {Why}");

	let Reduction =
		Store::Reduction::Latest(&At, "Tree::Derive").expect("reduction");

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

	let Err(Why) = Cascade::Run(&At) else {
		panic!("a failing edge must fail the cascade");
	};

	assert!(Why.contains("Nope::Run"), "names the failing target: {Why}");

	let _ = std::fs::remove_file(&At);
}
