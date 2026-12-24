//! # LibraryStore::Test::S2Reflow: cover computation, stale detection, resealing and batch reflow
//!
//! ## Contract
//!
//! - `Spatial::Cell::Region::Cover::Fn(<Cells>)` MUST sort and deduplicate valid 16-hex
//!   cells and MUST ignore invalid ones.
//! - `S2::Address::Reflow::Stale_Sequences`, `Stale_Flows` MUST name rows whose `Region`
//!   disagrees with the cover of their `Path`.
//! - `S2::Address::Reflow::Sequence`, `Flow` and `Shape` MUST recompute `Region` from
//!   `Path`, reseal `Digest`, and produce a row accepted by the family's
//!   `Validate`.
//! - `S2::Address::Reflow::All(<Sequences>, <Flows>, <Shapes>)` MUST count only changed
//!   rows and MUST return unchanged rows intact.
//! - Refuses validation of a reflowed row that still disagrees (mechanism:
//!   `Result` from the family `Validate`).
//!
//! ## Limits
//!
//! - Only default rows with an empty `Region` and one `Root>Child` path are
//!   exercised; deeper trees and malformed paths are not covered.
//! - Digest values are checked for change, not pinned to a specific digest.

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

#[path = "../Support.rs"]
mod Support;

#[path = "S2Reflow/Cover_Sorts_And_Dedups_Valid_Cells.rs"]
pub mod Cover_Sorts_And_Dedups_Valid_Cells;

#[path = "S2Reflow/A_Stale_Sequence_Is_Reflowed_And_Resealed.rs"]
pub mod A_Stale_Sequence_Is_Reflowed_And_Resealed;

#[path = "S2Reflow/Flows_And_Shapes_Reflow_The_Same_Way.rs"]
pub mod Flows_And_Shapes_Reflow_The_Same_Way;

#[path = "S2Reflow/Batch_Reflow_Counts_Only_Changed_Rows.rs"]
pub mod Batch_Reflow_Counts_Only_Changed_Rows;
