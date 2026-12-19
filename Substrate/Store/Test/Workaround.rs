//! Workaround row validation: required fields, kind, status and regime tokens.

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

use Store::Workaround::{Type, Validate};

fn Row() -> Type {
	Type {
		Cause:String::from("Obligation/Extension::Shared"),

		Derivation:String::from("test"),

		Element:String::from("Rest"),

		Evidence:String::from("marker:typescript-runtime"),

		Id:String::from("Rest/Example"),

		Kind:String::from("Workaround"),

		Mechanism:String::from("substitute"),

		Regime:vec![String::from("TierIPC=Node")],

		Retire:String::from("derive the runtime requirement from the manifest"),

		Status:String::from("Open"),

		Target:String::from("extensions/node_modules/typescript"),

		Witness:String::from("Rest/Test/Extension::Runtime_Entry_Exists"),
	}
}

#[test]
fn A_Complete_Row_Is_Accepted() {
	assert!(Validate(Path::new(""), &Row()).is_ok());
}

#[test]
fn Missing_Witness_Is_Refused() {
	let mut Each = Row();

	Each.Witness.clear();

	assert!(Validate(Path::new(""), &Each).is_err());
}

#[test]
fn Unknown_Regime_Token_Is_Refused() {
	let mut Each = Row();

	Each.Regime = vec![String::from("TierIPC=Tauri")];

	assert!(Validate(Path::new(""), &Each).is_err());

	Each.Regime = vec![String::from("Node")];

	assert!(Validate(Path::new(""), &Each).is_err());

	Each.Regime = Vec::new();

	assert!(Validate(Path::new(""), &Each).is_ok());
}

#[test]
fn Unknown_Kind_And_Status_Are_Refused() {
	let mut Each = Row();

	Each.Kind = String::from("Patch");

	assert!(Validate(Path::new(""), &Each).is_err());

	let mut Each = Row();

	Each.Status = String::from("Pending");

	assert!(Validate(Path::new(""), &Each).is_err());
}
