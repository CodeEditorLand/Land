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

use Kernel::Fix::{Fix, Fix_Error};

#[test]
fn settles_when_the_step_returns_the_same_state() {
	let Result =
		Fix(0u32, 5, |Current, _Pass| Ok::<u32, String>((*Current + 1).min(3)));

	assert_eq!(Result, Ok((3, 4)));
}

#[test]
fn immediate_fixed_point_returns_pass_one() {
	let Result = Fix(0u32, 5, |Current, _Pass| Ok::<u32, String>(*Current));

	assert_eq!(Result, Ok((0, 1)));
}

#[test]
fn limit_returns_the_last_state_and_the_pass_count() {
	let Result = Fix(0u32, 3, |Current, _Pass| Ok::<u32, String>(*Current + 1));

	assert_eq!(Result, Err(Fix_Error::Unsettled { Passes:3, State:3 }));
}

#[test]
fn oscillation_is_detected_before_the_limit() {
	let Result = Fix(0u32, 5, |Current, _Pass| {
		Ok::<u32, String>(match Current {
			0 => 1,

			_ => 0,
		})
	});

	assert_eq!(Result, Err(Fix_Error::Oscillates { Passes:2, State:0 }));
}

#[test]
fn zero_max_passes_returns_unsettled_with_the_initial_state() {
	let Result = Fix(7u32, 0, |Current, _Pass| Ok::<u32, String>(*Current + 1));

	assert_eq!(Result, Err(Fix_Error::Unsettled { Passes:0, State:7 }));
}

#[test]
fn step_error_stops_immediately() {
	let Result = Fix(0u32, 5, |Current, Pass| -> Result<u32, String> {
		if Pass == 2 {
			return Err(String::from("boom"));
		}

		Ok(*Current + 1)
	});

	assert_eq!(Result, Err(Fix_Error::Step(String::from("boom"))));
}
