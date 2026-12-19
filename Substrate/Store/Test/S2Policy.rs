//! S2Policy: validation, rail state lookup and the store round-trip.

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

use Store::S2Policy;

mod Support;

use Support::Scratch;

#[test]
fn The_Default_Policies_Validate() {
	let Row = S2Policy::Defaults();

	assert_eq!(Row.len(), 3);

	for Each in &Row {
		assert!(
			S2Policy::Validate(Path::new(""), Each).is_ok(),
			"policy `{}` validates",
			Each.Rail
		);

		assert_eq!(Each.State, "On");

		assert_eq!(Each.Cell, "1000000000000000");
	}
}

#[test]
fn State_Of_Finds_A_Rail_Or_Returns_None() {
	let Row = S2Policy::Defaults();

	assert_eq!(
		S2Policy::State_Of(&Row, "Rail/Capability.TauriIPC"),
		Some("On")
	);

	assert_eq!(S2Policy::State_Of(&Row, "Rail/Unknown"), None);
}

#[test]
fn Bad_Cell_State_And_Digest_Are_Refused() {
	let mut Each = S2Policy::Defaults().remove(0);

	Each.Cell = String::from("not-a-cell");

	Each.Digest = S2Policy::Digest_For(&Each);

	assert!(S2Policy::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2Policy::Defaults().remove(0);

	Each.State = String::from("Maybe");

	Each.Digest = S2Policy::Digest_For(&Each);

	assert!(S2Policy::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2Policy::Defaults().remove(0);

	Each.Digest = String::from("0000");

	assert!(S2Policy::Validate(Path::new(""), &Each).is_err());
}

#[test]
fn Policies_Round_Trip_Through_The_Store() {
	let At = Scratch("s2-policy");

	S2Policy::Write(&At, &S2Policy::Defaults()).expect("writes policies");

	let Back = S2Policy::Read(&At).expect("reads policies");

	assert_eq!(Back.len(), 3);

	let _ = std::fs::remove_file(&At);
}
