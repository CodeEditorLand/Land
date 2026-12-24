//! # LibraryStore::Test::Witness: `Witness!` generates an id, a requirement row and a probe
//!
//! ## Contract
//!
//! - `LibraryStore::Workflow::Witness! { Name, Element, Subject, Expected, Gate, Probe }`
//!   MUST generate an `ID` constant, a `Requirement()` row and a
//!   `Probe(<Store>) -> Result<(), String>` function.
//! - `Requirement()` MUST carry the generated id as `ID` and `Predicate`, the
//!   authored `Element`, `Status = "Open"` and `Source = "Witness!"`.
//! - `Probe(<Store>)` MUST run the authored closure and return its result,
//!   preserving the refusal text.
//! - Refuses a probe body that returns `Err(<Text>)` by returning that text
//!   unchanged (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Only an `Ok(())` probe and an `Err("symptom observed")` probe are covered;
//!   `Subject`, `Expected` and `Gate` field propagation is not asserted.
//! - The test does not inspect the generated source text beyond the observable
//!   items.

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

#[path = "Witness/Requirement_Names_Its_Id_Element_And_Gate.rs"]
pub mod Requirement_Names_Its_Id_Element_And_Gate;

#[path = "Witness/Probe_Runs_The_Authored_Body.rs"]
pub mod Probe_Runs_The_Authored_Body;

#[path = "Witness/Failing_Probe_Reports_Its_Error.rs"]
pub mod Failing_Probe_Reports_Its_Error;
