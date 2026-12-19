//! The Error contracts emitted as Rust enums, one per boundary.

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

use Store::Emit;

#[test]
fn error_enums_are_emitted_per_boundary() {
	let Errors = Store::Error::Defaults();

	let Text = Emit::Error_Enums(&Errors).expect("emits error enums");

	for Boundary in [
		"Document",
		"IPC",
		"ExtensionHost",
		"Configuration",
		"Storage",
		"Route",
		"Lifecycle",
		"Terminal",
	] {
		assert!(
			Text.contains(&format!("pub enum {Boundary}")),
			"missing enum {Boundary}"
		);
	}

	assert!(Text.contains("SaveError"));

	assert!(Text.contains("E_DOC_SAVE"));

	// Deterministic: the same rows render the same bytes.
	let Again = Emit::Error_Enums(&Errors).expect("emits again");

	assert_eq!(Text, Again);
}
