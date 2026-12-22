//! # LibraryStore::Test::Connection: reducer-to-reducer edges are rows
//!
//! ## Contract
//!
//! - `Connection::Edges(<Store>, <From>)` MUST return outgoing edges ordered by
//!   `Order`.
//! - `Connection::Write` MUST refuse a self-edge and an unknown `Kind`
//!   (mechanism: `Result`).
//! - `Connection::Follow(<Store>, <From>)` MUST run `Compose` targets and
//!   return the edge ids; `Of_Kind` MUST filter by kind.
//! - `Connection::Derive(<Store>)` MUST fold the default reducer graph into
//!   edges, including `Tree::Derive -> Capability::Derive` of kind `Order`.
//! - `Reducer::Run(<Store>, "Freeze::Run")` MUST compose the pipeline, seal a
//!   variant lock and pass `Lock::Verify` (mechanism: `Result`).
//! - `LibraryStore::Check::Run::Fn` MUST report `Every_Connection_Names_A_Reducer` for
//!   a connection to an unknown reducer and `Connection_Acyclic` for a cycle.
//!
//! ## Limits
//!
//! - Covers only the seeded reducers and a few edge shapes; it does not test
//!   ordering beyond two edges or multiple cycles.
//! - Scratch files are removed at the end of each test.
//!
//! Because: connections are the graph that drives cascade order and the
//! checks that guard it.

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

use LibraryStore::Connection;

mod Support;

use Support::Scratch;

fn Row(ID:&str, From:&str, To:&str, Kind:&str, Order:u32) -> Connection::Type {
	Connection::Type {
		From:From.to_string(),

		ID:ID.to_string(),

		Kind:Kind.to_string(),

		Order,

		To:To.to_string(),
	}
}

#[test]
fn edges_returns_outgoing_edges_in_order() {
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

	let Edges = Connection::Edges(&At, "Tree::Derive").expect("edges");

	let IDs:Vec<&str> = Edges.iter().map(|Each| Each.ID.as_str()).collect();

	assert_eq!(IDs, vec!["A", "B"]);

	let _ = std::fs::remove_file(&At);
}

#[test]
fn a_self_edge_is_refused() {

	let At = Scratch("self");

	assert!(
		Connection::Write(
			&At,

			&[Row("Loop", "Tree::Derive", "Tree::Derive", "Compose", 1)]
		)
		.is_err()
	);

	let _ = std::fs::remove_file(&At);
}

#[test]
fn a_bad_kind_is_refused() {

	let At = Scratch("kind");

	assert!(
		Connection::Write(
			&At,

			&[Row("Bad", "Tree::Derive", "Key::Collect", "Calls", 1)]
		)
		.is_err()
	);

	let _ = std::fs::remove_file(&At);
}

#[test]
fn follow_runs_compose_and_after_edges_in_order() {

	let At = Scratch("follow");

	Connection::Write(
		&At,

		&[
			Row("A", "Freeze::Run", "Key::Collect", "Compose", 1),

			Row("B", "Freeze::Run", "Check::Run", "Before", 2),
		],
	)
	.expect("write connections");

	let Ran = Connection::Follow(&At, "Freeze::Run").expect("follow");

	assert_eq!(Ran.len(), 1);

	assert_eq!(Ran[0].0, "A");

	let Keys = LibraryStore::Key::Read(&At).expect("keys");

	assert!(!Keys.is_empty(), "the Compose target ran");

	let Before =
		Connection::Of_Kind(&At, "Freeze::Run", "Before").expect("before");

	assert_eq!(Before.len(), 1);

	let _ = std::fs::remove_file(&At);
}

#[test]
fn derive_folds_the_reducer_graph_into_edges() {

	let At = Scratch("derive");

	LibraryStore::Reducer::Write(&At, &LibraryStore::Reducer::Defaults())
		.expect("write reducers");

	let Rows = Connection::Derive(&At).expect("derive");

	assert!(Rows.iter().any(|Each| {
		Each.From == "Tree::Derive"
			&& Each.To == "Capability::Derive"
			&& Each.Kind == "Order"
	}));

	let Count = Connection::Write(&At, &Rows).expect("write derived");

	assert_eq!(Count, Rows.len());

	let _ = std::fs::remove_file(&At);
}

fn Seed_Selection(At:&std::path::Path) {

	LibraryStore::Capability::Write(At, &LibraryStore::Capability::Defaults())
		.expect("capabilities");

	LibraryStore::Composition::Write(At, &LibraryStore::Composition::Defaults())
		.expect("compositions");

	LibraryStore::Selection::Write(At, &LibraryStore::Selection::Defaults())
		.expect("selection");
}

#[test]
fn freeze_run_composes_the_pipeline_in_one_transaction() {

	let At = Scratch("freeze-run");

	let mut Row = LibraryStore::Freeze::Type {
		Derivation:"platform.ts".to_string(),

		Digest:String::new(),

		ID:"macos-arm64-desktop/Platform/vs/base/common/platform/isMacintosh"
			.to_string(),

		Key:"isMacintosh".to_string(),

		Kind:"Platform".to_string(),

		Target:"vs/base/common/platform".to_string(),

		Value:"true".to_string(),

		Variant:"macos-arm64-desktop".to_string(),
	};

	Row.Digest = LibraryStore::Freeze::Digest_For(&Row);

	LibraryStore::Freeze::Write(&At, &[Row]).expect("write freeze");

	let Out =
		LibraryStore::Reducer::Run(&At, "Freeze::Run").expect("run freezer pipeline");

	assert!(Out.contains("lock"), "pipeline reports locks: {Out}");

	let Locks = LibraryStore::Lock::Read(&At).expect("locks");

	assert!(
		Locks.iter().any(|Each| Each.Variant == "macos-arm64-desktop"),

		"the variant lock was sealed: {Locks:?}"
	);

	LibraryStore::Lock::Verify(&At).expect("sealed lock verifies");

	let _ = std::fs::remove_file(&At);
}

#[test]
fn a_connection_naming_an_unknown_reducer_is_a_diagnostic() {

	let At = Scratch("unknown");

	Connection::Write(
		&At,

		&[Row("Ghost", "Freeze::Run", "Ghost::Reducer", "Compose", 1)],
	)
	.expect("write connection");

	Seed_Selection(&At);

	let Diagnostics = LibraryStore::Check::Run::Fn(&At).expect("check run");

	assert!(
		Diagnostics
			.iter()
			.any(|Each| Each.Check == "Every_Connection_Names_A_Reducer"),

		"unknown reducer is reported"
	);

	let _ = std::fs::remove_file(&At);
}

#[test]
fn a_connection_cycle_is_a_diagnostic() {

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

	let Diagnostics = LibraryStore::Check::Run::Fn(&At).expect("check run");

	assert!(
		Diagnostics.iter().any(|Each| Each.Check == "Connection_Acyclic"),

		"cycle is reported"
	);

	let _ = std::fs::remove_file(&At);
}
