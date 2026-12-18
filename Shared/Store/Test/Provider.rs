//! Provider and Transition validation, the state-machine edge lookup and the
//! store round-trip.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use std::path::Path;

use Store::{Provider, Transition};

mod Support;

use Support::Scratch;

#[test]
fn The_Default_Providers_And_Transitions_Validate() {
	let Providers = Provider::Defaults();

	assert!(!Providers.is_empty());

	for Each in &Providers {
		assert!(
			Provider::Validate(Path::new(""), Each).is_ok(),
			"provider `{}` validates",
			Each.Id
		);
	}

	let Transitions = Transition::Defaults();

	assert!(!Transitions.is_empty());

	for Each in &Transitions {
		assert!(
			Transition::Validate(Path::new(""), Each).is_ok(),
			"transition `{}` validates",
			Each.Id
		);
	}
}

#[test]
fn Provider_Refuses_Bad_Kind_State_Mock_And_Digest() {
	let mut Each = Provider::Defaults().remove(0);

	Each.Kind = String::from("Magic");

	Each.Digest = Provider::Digest_For(&Each);

	assert!(Provider::Validate(Path::new(""), &Each).is_err());

	let mut Each = Provider::Defaults().remove(0);

	Each.State = String::from("Gone");

	Each.Digest = Provider::Digest_For(&Each);

	assert!(Provider::Validate(Path::new(""), &Each).is_err());

	let mut Each = Provider::Defaults().remove(0);

	Each.Kind = String::from("Emulated");

	Each.Mock = String::new();

	Each.Digest = Provider::Digest_For(&Each);

	assert!(
		Provider::Validate(Path::new(""), &Each).is_err(),
		"an Emulated provider needs a mock"
	);

	let mut Each = Provider::Defaults().remove(0);

	Each.Digest = String::from("0000");

	assert!(Provider::Validate(Path::new(""), &Each).is_err());
}

#[test]
fn Transition_Refuses_Bad_Kinds_Self_Edge_And_Digest() {
	let mut Each = Transition::Defaults().remove(0);

	Each.To = String::from("Nowhere");

	Each.Digest = Transition::Digest_For(&Each);

	assert!(Transition::Validate(Path::new(""), &Each).is_err());

	let mut Each = Transition::Defaults().remove(0);

	Each.To = Each.From.clone();

	Each.Digest = Transition::Digest_For(&Each);

	assert!(Transition::Validate(Path::new(""), &Each).is_err());

	let mut Each = Transition::Defaults().remove(0);

	Each.Digest = String::from("0000");

	assert!(Transition::Validate(Path::new(""), &Each).is_err());
}

#[test]
fn Next_Finds_The_Declared_Edge_For_A_Surface() {
	let Rows = Transition::Defaults();

	let Found = Transition::Next(&Rows, "RendererMain/statusbar:set", "Emulated", "Handler_Exists")
		.expect("the mock-to-native edge applies to every surface");

	assert_eq!(Found.To, "Native");

	assert!(
		Transition::Next(&Rows, "RendererMain/statusbar:set", "Native", "Handler_Exists")
			.is_none(),
		"a native provider has no native-to-native edge"
	);
}

#[test]
fn Provider_And_Transition_Round_Trip() {
	let At = Scratch("provider");

	Provider::Write(&At, &Provider::Defaults()).expect("writes providers");

	Transition::Write(&At, &Transition::Defaults()).expect("writes transitions");

	assert_eq!(
		Provider::Read(&At).expect("reads providers").len(),
		Provider::Defaults().len()
	);

	assert_eq!(
		Transition::Read(&At).expect("reads transitions").len(),
		Transition::Defaults().len()
	);

	let _ = std::fs::remove_file(&At);
}
