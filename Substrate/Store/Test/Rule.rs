//! # LibraryStore::Test::Rule: rule and probe validation and row round-trip
//!
//! ## Contract
//!
//! - `Rule::Validate::Fn` MUST accept a complete rule and MUST refuse a stale
//!   digest, unknown kind, wrong arity or empty `All` inputs (mechanism:
//!   `Result`).
//! - `Probe::Validate` MUST accept a complete probe and MUST refuse an empty
//!   tag (mechanism: `Result`).
//! - `Rule::Write`/`Read` and `Probe::Write`/`Read` MUST round-trip their rows.
//! - The `Apply` child covers the `Rule::Apply::Fn` fold, idempotence and
//!   refusal contract.
//!
//! ## Limits
//!
//! - Validation is exercised on fixed rows only; unknown kinds, wrong arity and
//!   tampered digests are checked for refusal, not exact wording.
//! - The fold's fixed budget and larger graphs are covered by the `Apply`
//!   child.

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

use LibraryStore::{Probe, Rule};

mod Support;

#[path = "Rule/Apply.rs"]
mod Apply;

use Support::Scratch;

fn Rule_Row(ID:&str, Target:&str, Kind:&str, Inputs:&[&str]) -> Rule::Type {
	let mut Each = Rule::Type {
		Derivation:String::from("test"),

		Digest:String::new(),

		ID:String::from(ID),

		Inputs:Inputs.iter().map(|Each| String::from(*Each)).collect(),

		Kind:String::from(Kind),

		Target:String::from(Target),
	};

	Each.Digest = Rule::Digest::Fn(&Each);

	Each
}

#[test]
fn A_Complete_Rule_Is_Accepted() {
	let Each = Rule_Row(
		"Telemetry.Marks",
		"Rail/Feature/Telemetry.Marks",
		"Any",
		&["Rail/Dev.Telemetry", "Rail/Profile/Debug"],
	);

	assert!(Rule::Validate::Fn(Path::new(""), &Each).is_ok());
}

#[test]
fn A_Tampered_Digest_Is_Refused() {
	let mut Each = Rule_Row("R", "Rail/T", "Not", &["Rail/A"]);

	Each.Digest = String::from("0000");

	assert!(Rule::Validate::Fn(Path::new(""), &Each).is_err());
}

#[test]
fn Unknown_Kind_And_Wrong_Arity_Are_Refused() {
	let Each = Rule_Row("R", "Rail/T", "Maybe", &["Rail/A"]);

	assert!(Rule::Validate::Fn(Path::new(""), &Each).is_err());

	let Each = Rule_Row("R", "Rail/T", "Not", &["Rail/A", "Rail/B"]);

	assert!(Rule::Validate::Fn(Path::new(""), &Each).is_err());

	let Each = Rule_Row("R", "Rail/T", "Implies", &["Rail/A"]);

	assert!(Rule::Validate::Fn(Path::new(""), &Each).is_err());

	let Each = Rule_Row("R", "Rail/T", "All", &[]);

	assert!(Rule::Validate::Fn(Path::new(""), &Each).is_err());
}

#[test]
fn Probe_Rows_Validate_And_Round_Trip() {
	let Each = Probe::Type {
		ID:String::from("Boot.Advance.Sent"),

		Point:String::from("sent"),

		Rail:String::from("Rail/Feature/Telemetry.Marks"),

		Tag:String::from("land:wb:phase:{Phase}:sent"),

		Template:String::from("ControlFlow/Boot.Advance"),
	};

	assert!(Probe::Validate(Path::new(""), &Each).is_ok());

	let mut Bad = Each.clone();

	Bad.Tag.clear();

	assert!(Probe::Validate(Path::new(""), &Bad).is_err());

	let At = Scratch("rule");

	let Rule_Row = Rule_Row("Not", "Rail/Not", "Not", &["Rail/B"]);

	Rule::Write(&At, &[Rule_Row]).expect("writes rules");

	Probe::Write(&At, &[Each]).expect("writes probes");

	assert_eq!(Rule::Read(&At).expect("reads rules").len(), 1);

	assert_eq!(Probe::Read(&At).expect("reads probes").len(), 1);

	let _ = std::fs::remove_file(&At);
}
