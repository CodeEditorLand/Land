//! # LibraryStore::Test::Stream: the commitlog feed resumes from a cursor
//!
//! ## Contract
//!
//! - `Stream::Cursor(<At>)` MUST return `0` for an empty store and a positive
//!   position after a commit.
//! - `Stream::Since(<At>, <Cursor>)` MUST walk the commits after `<Cursor>` and
//!   MUST return an empty list when called with the latest cursor.
//! - The last step's `Table` field MUST name the tables written by the commit.
//! - Refuses a cursor or walk when the store cannot be read (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Only a single `Host_Entry` write is exercised; multi-commit ordering and
//!   cursor monotonicity across reopen are not tested.
//! - The test asserts that steps are non-empty, not their exact count or
//!   payload.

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

use LibraryStore::Stream;

mod Support;

use Support::Scratch;

#[test]
fn since_walks_commits_and_resumes_from_a_cursor() {
	let At = Scratch("since");

	assert_eq!(Stream::Cursor(&At).expect("cursor"), 0);

	LibraryStore::Host::Entry::Write(
		&At,
		&[LibraryStore::Host::Entry::Type {
			From:"a".to_string(),
			Host:"Tauri".to_string(),
			Mode:"Disk".to_string(),
			To:"b".to_string(),
		}],
	)
	.expect("write host entry");

	let Cursor = Stream::Cursor(&At).expect("cursor");

	assert!(Cursor > 0);

	let Steps = Stream::Since(&At, 0).expect("since");

	assert!(!Steps.is_empty());

	let Last = Steps.last().expect("last step");

	assert_eq!(Last.Table, vec!["Host_Entry"]);

	assert!(Stream::Since(&At, Cursor).expect("since cursor").is_empty());

	let _ = std::fs::remove_file(&At);
}
