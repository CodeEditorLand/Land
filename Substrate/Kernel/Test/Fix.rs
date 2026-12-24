//! # Kernel::Test::Fix: fixed-point iteration, pass counting and errors
//!
//! ## Contract
//!
//! - `Fix(<State>, <Max>, <Step>)` MUST stop when `<Step>` returns the same
//!   state and report `Ok((<State>, <Passes>))`.
//! - An immediate fixed point MUST return pass count 1.
//! - When the pass limit is reached, `Fix` MUST return
//!   `Err(Fix_Error::Unsettled { Passes, State })` with the last state and pass
//!   count (mechanism: `Result`).
//! - A step cycle MUST return `Err(Fix_Error::Oscillates { Passes, State })`
//!   before the limit (mechanism: `Result`).
//! - A `<Max>` of 0 MUST return `Unsettled` with pass count 0 and the initial
//!   state.
//! - A step error MUST stop immediately and return
//!   `Err(Fix_Error::Step(<Text>))` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Only `u32` states and a small number of passes are exercised; it does not
//!   test large limits or complex cycles.
//!
//! Because: convergence and refusal to loop forever are the entire contract of
//! the fixed-point combinator.
//!
//! Schema index: declares the test leaves under `Fix/`; each leaf owns one
//! test.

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

#[path = "Fix/Immediate_Fixed_Point_Returns_Pass_One.rs"]
pub mod Immediate_Fixed_Point_Returns_Pass_One;

#[path = "Fix/Limit_Returns_The_Last_State_And_The_Pass_Count.rs"]
pub mod Limit_Returns_The_Last_State_And_The_Pass_Count;

#[path = "Fix/Oscillation_Is_Detected_Before_The_Limit.rs"]
pub mod Oscillation_Is_Detected_Before_The_Limit;

#[path = "Fix/Settles_When_The_Step_Returns_The_Same_State.rs"]
pub mod Settles_When_The_Step_Returns_The_Same_State;

#[path = "Fix/Step_Error_Stops_Immediately.rs"]
pub mod Step_Error_Stops_Immediately;

#[path = "Fix/Zero_Max_Passes_Returns_Unsettled_With_The_Initial_State.rs"]
pub mod Zero_Max_Passes_Returns_Unsettled_With_The_Initial_State;
