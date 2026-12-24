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

mod Support;

#[path = "Stream/since_walks_commits_and_resumes_from_a_cursor.rs"]
pub mod since_walks_commits_and_resumes_from_a_cursor;
