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
//! - `FlowProjection::Id_Of(<Template>, <Selection>)` MUST return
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

use std::path::Path;

use LibraryStore::{ControlFlow, FlowProjection};

mod Support;

use Support::Scratch;

#[test]
fn The_Default_Template_And_Projection_Validate() {
	for Each in &ControlFlow::Defaults() {
		assert!(
			ControlFlow::Validate(Path::new(""), Each).is_ok(),
			"template `{}` validates",
			Each.ID
		);
	}

	for Each in &FlowProjection::Defaults() {
		assert!(
			FlowProjection::Validate(Path::new(""), Each).is_ok(),
			"projection `{}` validates",
			Each.ID
		);
	}
}

#[test]
fn ControlFlow_Refuses_Bad_Kind_And_Digest() {
	let mut Each = ControlFlow::Defaults().remove(0);

	Each.Kind = String::from("Goto");

	Each.Digest = ControlFlow::Digest_For(&Each);

	assert!(ControlFlow::Validate(Path::new(""), &Each).is_err());

	let mut Each = ControlFlow::Defaults().remove(0);

	Each.Digest = String::from("0000");

	assert!(ControlFlow::Validate(Path::new(""), &Each).is_err());
}

#[test]
fn FlowProjection_Refuses_Bad_Rail_Output_Kind_Status_And_Digest() {
	let mut Each = FlowProjection::Defaults().remove(0);

	Each.Rails = vec![String::from("Rail/Capability.TauriIPC")];

	Each.Digest = FlowProjection::Digest_For(&Each);

	assert!(
		FlowProjection::Validate(Path::new(""), &Each).is_err(),
		"a rail must be Rail=State"
	);

	let mut Each = FlowProjection::Defaults().remove(0);

	Each.Output_Kind = String::from("Blob");

	Each.Digest = FlowProjection::Digest_For(&Each);

	assert!(FlowProjection::Validate(Path::new(""), &Each).is_err());

	let mut Each = FlowProjection::Defaults().remove(0);

	Each.Status = String::from("Maybe");

	Each.Digest = FlowProjection::Digest_For(&Each);

	assert!(FlowProjection::Validate(Path::new(""), &Each).is_err());

	let mut Each = FlowProjection::Defaults().remove(0);

	Each.Digest = String::from("0000");

	assert!(FlowProjection::Validate(Path::new(""), &Each).is_err());
}

#[test]
fn The_Projection_Id_Is_Template_Slash_Selection() {
	assert_eq!(
		FlowProjection::Id_Of("ControlFlow/Boot.Advance", "Desktop"),
		"ControlFlow/Boot.Advance/Desktop"
	);
}

#[test]
fn ControlFlow_And_Projection_Round_Trip() {
	let At = Scratch("control-flow");

	ControlFlow::Write(&At, &ControlFlow::Defaults())
		.expect("writes templates");

	FlowProjection::Write(&At, &FlowProjection::Defaults())
		.expect("writes projections");

	assert_eq!(
		ControlFlow::Read(&At).expect("reads templates").len(),
		ControlFlow::Defaults().len()
	);

	assert_eq!(
		FlowProjection::Read(&At).expect("reads projections").len(),
		FlowProjection::Defaults().len()
	);

	let _ = std::fs::remove_file(&At);
}
