//! # LibraryStore::Test::ControlFlow: control-flow template and projection validation
//!
//! ## Contract
//!
//! - Every `ControlFlow::Defaults()` and `FlowProjection::Defaults()` row MUST
//!   pass `Validate`.
//! - `ControlFlow::Validate` MUST refuse a `Kind` outside the allowed set and a
//!   digest that does not match the row, even when the digest is recomputed
//!   (mechanism: `Result`).
//! - `FlowProjection::Validate` MUST refuse a rail that is not `Rail=State`, an
//!   unknown `Output_Kind`, an unknown `Status` and a bad digest (mechanism:
//!   `Result`).
//! - `FlowProjection::ID_Of(<Template>, <Selection>)` MUST return
//!   `<Template>/<Selection>`.
//! - `Write`/`Read` MUST round-trip both families with the same row count.
//!
//! ## Limits
//!
//! - Covers only the default rows and one mutated row per refusal; it does not
//!   enumerate every allowed kind or status.
//! - Scratch files are removed at the end of the test.
//!
//! Because: templates and projections are validated before they enter the
//! store, so each refusal is the boundary.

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

#[path = "ControlFlow/The_Default_Template_And_Projection_Validate.rs"]
pub mod The_Default_Template_And_Projection_Validate;

#[path = "ControlFlow/ControlFlow_Refuses_Bad_Kind_And_Digest.rs"]
pub mod ControlFlow_Refuses_Bad_Kind_And_Digest;

#[path = "ControlFlow/FlowProjection_Refuses_Bad_Rail_Output_Kind_Status_And_Digest.rs"]
pub mod FlowProjection_Refuses_Bad_Rail_Output_Kind_Status_And_Digest;

#[path = "ControlFlow/The_Projection_ID_Is_Template_Slash_Selection.rs"]
pub mod The_Projection_ID_Is_Template_Slash_Selection;

#[path = "ControlFlow/ControlFlow_And_Projection_Round_Trip.rs"]
pub mod ControlFlow_And_Projection_Round_Trip;
