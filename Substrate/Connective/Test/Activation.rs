//! # Connective::Test::Activation: activation vocabulary and chain checks
//!
//! ## Contract
//!
//! - Every `Machine`, `State`, `Reason` and `Outcome` value MUST round-trip
//!   through `Name::Fn`/`Parse::Fn`; an unknown name MUST parse to `None`
//!   (mechanism: `Option`).
//! - `Cue::New::Fn(<Name>, <Machine>)` and `Guard::New::Fn(<Name>, <Allowed>)`
//!   MUST round-trip through `Text::Fn`/`Parse::Fn` and MUST refuse an empty
//!   name via `Check::Fn` (mechanism: `Result`).
//! - `Activation::Parse::Fn`, `Invocation::Parse::Fn` and `Receipt::Parse::Fn`
//!   MUST return `None` for malformed text (mechanism: `Option`).
//! - `Invocation::New::Fn(<Activation>)` MUST start at attempt 1; `Next::Fn`
//!   MUST increment and saturate at `u32::MAX`.
//! - `Receipt::Passed::Fn` MUST be true only for `Outcome::Completed`.
//! - `Activation::Transition::Fn(<State>)` MUST follow the allowed state
//!   machine and MUST refuse a disallowed or guard-blocked transition
//!   (mechanism: `Result`).
//! - An activation, invocation and receipt MUST each pass `Check::Fn` and
//!   round-trip through `Text::Fn`/`Parse::Fn`.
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

//! Schema index: declares the test leaves under `Activation/`; each leaf owns
//! one test.
#[path = "Activation/Vocabulary_Names_Round_Trip.rs"]
pub mod Vocabulary_Names_Round_Trip;

#[path = "Activation/Cue_And_Guard_Round_Trip.rs"]
pub mod Cue_And_Guard_Round_Trip;

#[path = "Activation/Parse_Refuses_Malformed_Records.rs"]
pub mod Parse_Refuses_Malformed_Records;

#[path = "Activation/Receipt_Passed_Only_For_Completed.rs"]
pub mod Receipt_Passed_Only_For_Completed;

#[path = "Activation/Cue_And_Guard_Checks_Refuse_Empty_Names.rs"]
pub mod Cue_And_Guard_Checks_Refuse_Empty_Names;

#[path = "Activation/Invocation_Next_Saturates_At_Max.rs"]
pub mod Invocation_Next_Saturates_At_Max;

#[path = "Activation/Activation_Chain_Checks_And_Round_Trips.rs"]
pub mod Activation_Chain_Checks_And_Round_Trips;

#[path = "Activation/State_Transitions_Are_Checked.rs"]
pub mod State_Transitions_Are_Checked;
