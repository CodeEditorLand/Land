//! # LibraryStore::Test::Cascade: cascade order over Connection edges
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
//!
//! Test harness: Cascade declares the `Run` child and the shared reducer,
//! seed and edge helpers.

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

use LibraryStore::Connection;

mod Support;

#[path = "Cascade/Run.rs"]
mod Run;

fn Reducer_Row(
	ID:&str,
	Kind:&str,
	Writes:&[&str],
) -> LibraryStore::Reducer::Type {
	LibraryStore::Reducer::Type {
		Element:"Store".to_string(),

		ID:ID.to_string(),

		Kind:Kind.to_string(),

		Lifecycle:String::new(),

		Reads:vec![],

		Writes:Writes.iter().map(|Each| Each.to_string()).collect(),
	}
}

fn Seed(At:&std::path::Path) {
	LibraryStore::Reducer::Write(
		At,
		&[
			Reducer_Row("Tree::Derive", "Reduce", &["Tree"]),
			Reducer_Row("Key::Collect", "Derive", &["Keys"]),
		],
	)
	.expect("write reducers");
}

fn Edge(ID:&str, From:&str, To:&str, Kind:&str) -> Connection::Type {
	Connection::Type {
		From:From.to_string(),

		ID:ID.to_string(),

		Kind:Kind.to_string(),

		Order:1,

		To:To.to_string(),
	}
}
