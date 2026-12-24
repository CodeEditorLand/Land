//! # LibraryStore::Test::Schedule: timed triggers are rows and due rows run once
//!
//! ## Contract
//!
//! - `Schedule::Due(<At>, <Now>)` MUST return only rows whose time is at or
//!   before `<Now>`.
//! - `Schedule::Run_Due(<At>, <Now>)` MUST run due `Reducer` rows, remove a
//!   `Once` row, advance an `Every:<Seconds>` row to `<Now>` plus its interval,
//!   and report the `(ID, Result)` outcomes.
//! - A `Procedure` row MUST run outside the reducer transaction, and
//!   `Procedure::Dispatch` MUST refuse to run inside a transaction (mechanism:
//!   `Result`).
//! - `Schedule::Write` MUST refuse an unknown `Kind` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Uses fixed ISO timestamps and a fixed reducer; real wall-clock scheduling
//!   and interval drift are not covered.
//! - Only `Reducer` and `Procedure` kinds with `Once`/`Every` repeats are
//!   exercised.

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

#[path = "Schedule/due_returns_only_the_rows_at_or_before_now.rs"]
pub mod due_returns_only_the_rows_at_or_before_now;

#[path = "Schedule/run_due_runs_a_once_reducer_and_removes_the_row.rs"]
pub mod run_due_runs_a_once_reducer_and_removes_the_row;

#[path = "Schedule/an_interval_runs_and_advances_to_now_plus_seconds.rs"]
pub mod an_interval_runs_and_advances_to_now_plus_seconds;

#[path = "Schedule/a_procedure_schedule_runs_outside_the_reducer_transaction.rs"]
pub mod a_procedure_schedule_runs_outside_the_reducer_transaction;

#[path = "Schedule/a_procedure_refuses_to_run_inside_a_transaction.rs"]
pub mod a_procedure_refuses_to_run_inside_a_transaction;

#[path = "Schedule/a_bad_kind_is_refused.rs"]
pub mod a_bad_kind_is_refused;
