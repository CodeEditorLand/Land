//! # Connective::Test::Activation: activation vocabulary and chain checks
//!
//! ## Contract
//!
//! - Every `Machine`, `State`, `Reason` and `Outcome` value MUST round-trip
//!   through `Name()`/`Parse()`; an unknown name MUST parse to `None`
//!   (mechanism: `Option`).
//! - `Cue::New(<Name>, <Machine>)` and `Guard::New(<Name>, <Allowed>)` MUST
//!   round-trip through `Text()`/`Parse()` and MUST refuse an empty name via
//!   `Check()` (mechanism: `Result`).
//! - `Activation::Parse`, `Invocation::Parse` and `Receipt::Parse` MUST return
//!   `None` for malformed text (mechanism: `Option`).
//! - `Invocation::New(<Activation>)` MUST start at attempt 1; `Next()` MUST
//!   increment and saturate at `u32::MAX`.
//! - `Receipt::Passed()` MUST be true only for `Outcome::Completed`.
//! - `Activation::Transition(<State>)` MUST follow the allowed state machine
//!   and MUST refuse a disallowed or guard-blocked transition (mechanism:
//!   `Result`).
//! - An activation, invocation and receipt MUST each pass `Check()` and
//!   round-trip through `Text()`/`Parse()`.
//!
//! ## Limits
//!
//! - The state machine is checked for the listed edges only; not every state
//!   pair is enumerated.
//! - No persistence, clock or store interaction is tested.
//!
//! Because: the activation chain is the audit record of a guarded transition,
//! so parse symmetry and refusal of malformed records are its contract.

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

use Operational::Activation::{
	Activation,
	Cue,
	Guard,
	Invocation,
	Machine,
	Outcome,
	Reason,
	Receipt,
	State,
};

#[test]
fn Vocabulary_Names_Round_Trip() {
	for Each in Machine::All() {
		assert_eq!(Machine::Parse(Each.Name()), Some(Each));
	}

	for Each in State::All() {
		assert_eq!(State::Parse(Each.Name()), Some(Each));
	}

	for Each in Reason::All() {
		assert_eq!(Reason::Parse(Each.Name()), Some(Each));
	}

	for Each in Outcome::All() {
		assert_eq!(Outcome::Parse(Each.Name()), Some(Each));
	}

	assert_eq!(Outcome::Parse("Completed"), Some(Outcome::Completed));

	assert_eq!(Outcome::Parse("missing"), None);
}

#[test]
fn Cue_And_Guard_Round_Trip() {
	let Cue = Cue::New("build.cell", Machine::Build);

	assert_eq!(Cue::Parse(&Cue.Text()), Some(Cue));

	let Guard = Guard::New("allowed", true);

	assert_eq!(Guard::Parse(&Guard.Text()), Some(Guard));
}

#[test]
fn Parse_Refuses_Malformed_Records() {
	assert!(Activation::Parse("bad").is_none());

	assert!(Invocation::Parse("bad").is_none());

	assert!(Receipt::Parse("bad").is_none());

	assert!(Cue::Parse("bad").is_none());

	assert!(Guard::Parse("bad").is_none());
}

#[test]
fn Receipt_Passed_Only_For_Completed() {
	let Active = Activation::New(
		Cue::New("build.cell", Machine::Build),
		Guard::New("allowed", true),
	);

	let Attempt = Invocation::New(Active);

	assert!(Receipt::New(Attempt.clone(), Outcome::Completed, "ok").Passed());

	assert!(!Receipt::New(Attempt.clone(), Outcome::Refused, "no").Passed());

	assert!(!Receipt::New(Attempt, Outcome::Failed, "err").Passed());
}

#[test]
fn Cue_And_Guard_Checks_Refuse_Empty_Names() {
	assert!(Cue::New("", Machine::Build).Check().is_err());

	assert!(Cue::New("build.cell", Machine::Build).Check().is_ok());

	assert!(Guard::New("", true).Check().is_err());

	assert!(Guard::New("allowed", true).Check().is_ok());
}

#[test]
fn Invocation_Next_Saturates_At_Max() {
	let Active = Activation::New(
		Cue::New("build.cell", Machine::Build),
		Guard::New("allowed", true),
	);

	let First = Invocation::New(Active);

	assert_eq!(First.Attempt, 1);

	let Second = First.Next();

	assert_eq!(Second.Attempt, 2);

	let Max =
		Invocation { Activation:Second.Activation.clone(), Attempt:u32::MAX };

	assert_eq!(Max.Next().Attempt, u32::MAX);
}

#[test]
fn Activation_Chain_Checks_And_Round_Trips() {
	let Cue = Cue::New("build.cell", Machine::Build);

	let Guard = Guard::New("allowed", true);

	let mut Active = Activation::New(Cue, Guard);

	Active.Check().unwrap();

	assert!(!Active.Is_Active());

	Active.Transition(State::Active).unwrap();

	assert!(Active.Is_Active());

	assert_eq!(
		Activation::Parse(&Active.Text()).unwrap().Text(),
		Active.Text()
	);

	let Attempt = Invocation::New(Active);

	Attempt.Check().unwrap();

	assert_eq!(
		Invocation::Parse(&Attempt.Text()).unwrap().Text(),
		Attempt.Text()
	);

	let Receipt = Receipt::New(Attempt, Outcome::Completed, "digest");

	Receipt.Check().unwrap();

	assert!(Receipt.Passed());

	assert_eq!(Receipt::Parse(&Receipt.Text()).unwrap().Text(), Receipt.Text());
}

#[test]
fn State_Transitions_Are_Checked() {
	assert!(State::Idle.Can_Transition(State::Ready));

	assert!(State::Ready.Can_Transition(State::Active));

	assert!(!State::Idle.Can_Transition(State::Active));

	assert!(State::Active.Can_Transition(State::Suspended));

	assert!(State::Suspended.Can_Transition(State::Active));

	assert!(!State::Stopped.Can_Transition(State::Active));

	let mut Active = Activation::New(
		Cue::New("build.cell", Machine::Build),
		Guard::New("blocked", false),
	);

	assert!(Active.Transition(State::Active).is_err());

	Active.Transition(State::Ready).unwrap();

	Active.Transition(State::Active).unwrap();
}
