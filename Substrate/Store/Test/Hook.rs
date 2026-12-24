//! # LibraryStore::Test::Hook: hook rows attach a reducer to a table write
//!
//! ## Contract
//!
//! - `Hook::Attached(<At>, <Table>, <Phase>)` MUST return the matching hooks
//!   ordered by `Order` then `ID`.
//! - `Hook::Dispatch(<At>, <Table>, <Phase>)` MUST run the attached reducers
//!   and return their `(ID, Result)` outcomes.
//! - A family write MUST run its attached `After` reducer; a failing reducer
//!   MUST fail the write and roll back the table rows (mechanism: `Result`).
//! - Refuses a hook with an unknown phase at write time (mechanism: `Result`
//!   from `Hook::Write`).
//!
//! ## Limits
//!
//! - Only `Write`/`After` hooks on `Host_Entry` with `Key::Collect` and one
//!   unknown reducer are covered.
//! - Ordering is asserted only for two rows with distinct orders; equal-order
//!   tie-breaking is not exercised.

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

#[path = "Hook/attached_orders_by_order_then_id.rs"]
pub mod attached_orders_by_order_then_id;

#[path = "Hook/dispatch_runs_the_attached_reducer.rs"]
pub mod dispatch_runs_the_attached_reducer;

#[path = "Hook/a_write_runs_the_attached_reducer.rs"]
pub mod a_write_runs_the_attached_reducer;

#[path = "Hook/a_hook_with_an_unknown_phase_is_refused.rs"]
pub mod a_hook_with_an_unknown_phase_is_refused;

#[path = "Hook/a_failing_hook_rolls_back_the_write.rs"]
pub mod a_failing_hook_rolls_back_the_write;
