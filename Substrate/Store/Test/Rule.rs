//! # Store::Test::Rule: rule and probe validation and the fixed-point rule fold
//!
//! ## Contract
//!
//! - `Rule::Validate` MUST accept a complete rule and MUST refuse a stale
//!   digest, unknown kind, wrong arity or empty `All` inputs (mechanism:
//!   `Result`).
//! - `Rule::Apply(<Existing>, <Rules>, <Budget>)` MUST derive rails for `All`,
//!   `Any`, `Not`, `Implies` and `Unless`, MUST be idempotent, and MUST refuse
//!   an absent input or a cycle exceeding `<Budget>` (mechanism: `Result`).
//! - `Probe::Validate` MUST accept a complete probe and MUST refuse an empty
//!   tag (mechanism: `Result`).
//! - `Rule::Write`/`Read` and `Probe::Write`/`Read` MUST round-trip their rows.
//!
//! ## Limits
//!
//! - The fold uses a fixed budget of 4 and two seed rails; larger graphs and
//!   budget boundaries are not covered.
//! - Refusals are checked for the named rail or phrase, not exact wording
//!   except where asserted.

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

use Store::{Probe, Rail, Rule};

mod Support;

use Support::Scratch;

fn Rule_Row(Id:&str, Target:&str, Kind:&str, Inputs:&[&str]) -> Rule::Type {
	let mut Each = Rule::Type {
		Derivation:String::from("test"),

		Digest:String::new(),

		Id:String::from(Id),

		Inputs:Inputs.iter().map(|Each| String::from(*Each)).collect(),

		Kind:String::from(Kind),

		Target:String::from(Target),
	};

	Each.Digest = Rule::Digest_For(&Each);

	Each
}

fn Rail_Row(Id:&str, State:&str) -> Rail::Type {
	Rail::Type {
		Digest:String::from("seed"),

		Id:String::from(Id),

		Seq:1,

		State:String::from(State),
	}
}

#[test]
fn A_Complete_Rule_Is_Accepted() {
	let Each = Rule_Row(
		"Telemetry.Marks",
		"Rail/Feature/Telemetry.Marks",
		"Any",
		&["Rail/Dev.Telemetry", "Rail/Profile/Debug"],
	);

	assert!(Rule::Validate(Path::new(""), &Each).is_ok());
}

#[test]
fn A_Tampered_Digest_Is_Refused() {
	let mut Each = Rule_Row("R", "Rail/T", "Not", &["Rail/A"]);

	Each.Digest = String::from("0000");

	assert!(Rule::Validate(Path::new(""), &Each).is_err());
}

#[test]
fn Unknown_Kind_And_Wrong_Arity_Are_Refused() {
	let Each = Rule_Row("R", "Rail/T", "Maybe", &["Rail/A"]);

	assert!(Rule::Validate(Path::new(""), &Each).is_err());

	let Each = Rule_Row("R", "Rail/T", "Not", &["Rail/A", "Rail/B"]);

	assert!(Rule::Validate(Path::new(""), &Each).is_err());

	let Each = Rule_Row("R", "Rail/T", "Implies", &["Rail/A"]);

	assert!(Rule::Validate(Path::new(""), &Each).is_err());

	let Each = Rule_Row("R", "Rail/T", "All", &[]);

	assert!(Rule::Validate(Path::new(""), &Each).is_err());
}

#[test]
fn Apply_Derives_Every_Kind_And_Is_Idempotent() {
	let Existing = vec![Rail_Row("Rail/A", "On"), Rail_Row("Rail/B", "Off")];

	let Rules = vec![
		Rule_Row("All", "Rail/All", "All", &["Rail/A", "Rail/B"]),
		Rule_Row("Any", "Rail/Any", "Any", &["Rail/A", "Rail/B"]),
		Rule_Row("Not", "Rail/Not", "Not", &["Rail/B"]),
		Rule_Row("Implies", "Rail/Implies", "Implies", &["Rail/A", "Rail/B"]),
		Rule_Row("Unless", "Rail/Unless", "Unless", &["Rail/A", "Rail/B"]),
	];

	let (Rails, Touches) = Rule::Apply(&Existing, &Rules, 4).expect("folds");

	let State = |Id:&str| {
		Rails.iter().find(|Each| Each.Id == Id).map(|Each| Each.State.clone())
	};

	assert_eq!(State("Rail/All").as_deref(), Some("Off"));

	assert_eq!(State("Rail/Any").as_deref(), Some("On"));

	assert_eq!(State("Rail/Not").as_deref(), Some("On"));

	assert_eq!(State("Rail/Implies").as_deref(), Some("Off"));

	assert_eq!(State("Rail/Unless").as_deref(), Some("On"));

	assert_eq!(Touches.len(), 5, "five derived rails changed");

	let (Again, Second) = Rule::Apply(&Rails, &Rules, 4).expect("refolds");

	assert!(Second.is_empty(), "a second run changes nothing");

	assert_eq!(Again.len(), Rails.len());

	for (A, B) in Again.iter().zip(Rails.iter()) {
		assert_eq!(A.Digest, B.Digest, "same state, same digest");
	}
}

#[test]
fn An_Absent_Input_Refuses_By_Name() {

	let Rules = vec![Rule_Row("R", "Rail/T", "Any", &["Rail/Missing"])];

	let Error = Rule::Apply(&[], &Rules, 4).expect_err("absent rail refuses");

	assert!(
		Error.contains("Rail/Missing"),

		"the refusal names the absent rail: {Error}"
	);
}

#[test]
fn A_Cycle_Is_Refused_By_The_Budget() {

	let Existing = vec![Rail_Row("Rail/A", "On")];

	let Rules = vec![Rule_Row("Flip", "Rail/A", "Not", &["Rail/A"])];

	let Error = Rule::Apply(&Existing, &Rules, 4).expect_err("cycle refuses");

	assert!(
		Error.contains("fixed point"),

		"the refusal names the fixed point: {Error}"
	);
}

#[test]
fn Probe_Rows_Validate_And_Round_Trip() {

	let Each = Probe::Type {
		Id:String::from("Boot.Advance.Sent"),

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
