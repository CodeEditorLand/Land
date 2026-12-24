//! # LibraryStore::Test::Machine: lifecycle transition rows and the pure reducers
//!
//! ## Contract
//!
//! - `Machine::Validate` MUST accept a complete transition row and MUST refuse
//!   an empty `Guard`, naming the transition (mechanism: `Result`).
//! - `Machine::Write`/`Read` MUST round-trip the transition rows.
//! - `Machine::Advance::Fn` MUST return the `To` state of the declared
//!   transition and MUST refuse an event with no transition by machine, state
//!   and event name (mechanism: `Result`); rows of another machine MUST NOT
//!   fire.
//! - `Machine::States::Fn` MUST return the sorted, deduplicated `From` and `To`
//!   states of one machine and MUST exclude another machine's states.
//!
//! ## Limits
//!
//! - Scratch store only; the authored `Defaults()` table is not pinned row by
//!   row.
//! - The reducers are pure lookups over explicit fixture rows; no store is
//!   opened.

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

mod Support;

#[path = "Machine/Advance.rs"]
pub mod Advance;

#[path = "Machine/States.rs"]
pub mod States;

#[path = "Machine/A_Complete_Transition_Is_Accepted_And_A_Missing_Guard_Is_Refused.rs"]
pub mod A_Complete_Transition_Is_Accepted_And_A_Missing_Guard_Is_Refused;

#[path = "Machine/Machine_Rows_Round_Trip_On_A_Scratch_Store.rs"]
pub mod Machine_Rows_Round_Trip_On_A_Scratch_Store;
