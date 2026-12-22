//! # LibraryStore::Test::Witness: `Witness!` generates an id, a requirement row and a probe
//!
//! ## Contract
//!
//! - `LibraryStore::Witness! { Name, Element, Subject, Expected, Gate, Probe }`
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

use std::path::Path;

/// The passing witness example: an `Ok(())` probe.
pub mod Example {
	LibraryStore::Witness! {
		Name: Example_Probe,

		Element: "Store",

		Subject: "Test/Witness",

		Expected: "the probe body runs and returns Ok",

		Gate: "cargo test -p Store --test Witness",

		Probe: |_Store: &std::path::Path| Ok(())
	}
}

#[test]
fn Requirement_Names_Its_Id_Element_And_Gate() {
	let Row = Example::Requirement();

	assert_eq!(Example::ID, "Example_Probe");

	assert_eq!(Row.Element, "Store");

	assert_eq!(Row.ID, "Example_Probe");

	assert_eq!(Row.Predicate, "Example_Probe");

	assert_eq!(Row.Status, "Open");

	assert_eq!(Row.Source, "Witness!");
}

#[test]
fn Probe_Runs_The_Authored_Body() {
	assert!(Example::Probe(Path::new("")).is_ok());
}

/// The failing witness example: an `Err` probe carrying a symptom.
pub mod Failing {
	LibraryStore::Witness! {
		Name: Failing_Probe,

		Element: "Store",

		Subject: "Test/Witness",

		Expected: "a probe that refuses names the symptom",

		Gate: "cargo test -p Store --test Witness",

		Probe: |_Store: &std::path::Path| Err(String::from("symptom observed"))
	}
}

#[test]
fn Failing_Probe_Reports_Its_Error() {
	assert_eq!(Failing::Probe(Path::new("")).unwrap_err(), "symptom observed");
}
