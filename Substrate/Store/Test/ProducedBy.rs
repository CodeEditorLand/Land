//! # LibraryStore::Test::ProducedBy: producer edges record a binary digest and survive an upsert
//!
//! ## Contract
//!
//! - `ProducedBy::Record(<At>, <Artifact>, <Label>, <Profile>, <Binary>,
//!   <Lock>)` MUST record an edge whose `ID` is `<Artifact>/<Label>` and whose
//!   `Binary_Digest` is a 64-character hex digest of the binary.
//! - Recording a second edge MUST NOT remove the first edge;
//!   `ProducedBy::For_Artifact(<At>, <Artifact>)` MUST return the recorded rows
//!   for that artifact.
//! - Refuses a record or lookup when the store or binary cannot be read
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Only the digest length is asserted, not its value or algorithm.
//! - Both edges use the same binary and lock, so digest-change and
//!   lock-rotation behavior are not covered.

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

#[path = "ProducedBy/RecordDigestsTheBinaryAndKeepsOtherEdges.rs"]
pub mod RecordDigestsTheBinaryAndKeepsOtherEdges;
