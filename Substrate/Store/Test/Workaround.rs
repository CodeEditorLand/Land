//! Workaround row validation: required fields, kind, status and regime tokens.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use std::path::Path;

use Store::Workaround::{Type, Validate};

fn Row() -> Type {
	Type {
		Id:String::from("Rest/Example"),

		Element:String::from("Rest"),

		Kind:String::from("Workaround"),

		Regime:vec![String::from("TierIPC=Node")],

		Target:String::from("extensions/node_modules/typescript"),

		Mechanism:String::from("substitute"),

		Cause:String::from("Obligation/Extension::Shared"),

		Retire:String::from("derive the runtime requirement from the manifest"),

		Witness:String::from("Rest/Test/Extension::Runtime_Entry_Exists"),

		Evidence:String::from("marker:typescript-runtime"),

		Status:String::from("Open"),

		Derivation:String::from("test"),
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
