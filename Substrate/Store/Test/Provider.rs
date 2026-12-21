//! # Store::Test::Provider: provider and transition validation, edge lookup and swallow rules
//!
//! ## Contract
//!
//! - `Provider::Defaults()` and `Transition::Defaults()` MUST validate;
//!   `Provider::Validate` MUST refuse unknown kind/state, an `Emulated`
//!   provider without a mock, or stale digest, and `Transition::Validate` MUST
//!   refuse unknown states, self-edges or stale digest (mechanism: `Result`).
//! - `Transition::Next(<Rows>, <Surface>, <From>, <Condition>)` MUST return the
//!   matching edge and `None` when no edge applies.
//! - `Provider::Swallow_Rules(<Providers>)` MUST map active provider kinds to
//!   their rules and MUST ignore retired providers;
//!   `Provider::Swallow_Map_Text` MUST render those rules in the TypeScript
//!   form.
//! - `Provider::Write`/`Read` and `Transition::Write`/`Read` MUST round-trip
//!   the defaults.
//!
//! ## Limits
//!
//! - Only the default rows and one surface/condition lookup are exercised;
//!   custom provider kinds and transition graphs are not covered.
//! - The emitted swallow map is checked by substring, not compiled or executed.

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
			Each.ID
		);
	}

	let Transition = Transition::Defaults();

	assert!(!Transition.is_empty());

	for Each in &Transition {
		assert!(
			Transition::Validate(Path::new(""), Each).is_ok(),
			"transition `{}` validates",
			Each.ID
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
	let Row = Transition::Defaults();

	let Found = Transition::Next(
		&Row,
		"RendererMain/statusbar:set",
		"Emulated",
		"Handler_Exists",
	)
	.expect("the mock-to-native edge applies to every surface");

	assert_eq!(Found.To, "Native");

	assert!(
		Transition::Next(
			&Row,
			"RendererMain/statusbar:set",
			"Native",
			"Handler_Exists"
		)
		.is_none(),
		"a native provider has no native-to-native edge"
	);
}

#[test]
fn Swallow_Rules_Map_Each_Active_Provider_Kind() {
	let Row = Provider::Defaults();

	let Rules = Provider::Swallow_Rules(&Row);

	let Find = |Pattern:&str| {
		Rules
			.iter()
			.find(|Each| Each.0 == Pattern)
			.map(|Each| (Each.1.clone(), Each.2.clone()))
	};

	assert_eq!(
		Find("statusbar:set"),
		Some((String::from("SWALLOW"), String::from("Wind")))
	);

	assert_eq!(
		Find("telemetry:*"),
		Some((String::from("DISCARD"), String::from("None")))
	);

	assert_eq!(
		Find("MountainIPCInvoke"),
		Some((String::from("SWALLOW"), String::from("Mountain")))
	);

	let mut Retired = Row[0].clone();

	Retired.State = String::from("Retired");

	Retired.Digest = Provider::Digest_For(&Retired);

	assert!(
		Provider::Swallow_Rules(&[Retired])
			.iter()
			.all(|Each| Each.0 != "statusbar:set"),
		"a retired provider contributes no rule"
	);

	let Text = Provider::Swallow_Map_Text(&Row);

	assert!(
		Text.contains(
			"{ pattern: \"statusbar:set\", action: \"SWALLOW\", redirectTo: \
			 \"Wind\" }"
		),
		"the TS projection carries the native rule: {Text}"
	);

	assert!(
		Text.contains(
			"{ pattern: \"telemetry:*\", action: \"DISCARD\", redirectTo: \
			 \"None\" }"
		),
		"the TS projection carries the discard rule: {Text}"
	);
}

#[test]
fn Provider_And_Transition_Round_Trip() {
	let At = Scratch("provider");

	Provider::Write(&At, &Provider::Defaults()).expect("writes providers");

	Transition::Write(&At, &Transition::Defaults())
		.expect("writes transitions");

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
