//! # LibraryStore::Test::S2Gate: closure checks over the S2 rows and the store read
//!
//! ## Contract
//!
//! - `S2::Address::Gate::Check(<Shapes>, <Invocations>, <Sequences>, <Flows>,
//!   <Policies>)` MUST return no issues for the default rows.
//! - It MUST report an invocation naming an absent sequence, a sequence naming
//!   an absent invocation, a flow naming an absent sequence, a policy with a
//!   non-16-hex cell, and a flow whose cover disagrees with its path.
//! - `S2::Address::Gate::Run(<At>)` MUST read the five S2 tables and MUST report a
//!   broken invocation from the stored rows.
//! - Refuses a run when the store or one of the five tables cannot be read
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Issues are checked by substring; other closure failures and combined issue
//!   ordering are not covered.
//! - All rows derive from defaults with one field mutated at a time.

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

#[path = "../Support.rs"]
mod Support;

#[path = "S2Gate/The_Default_S2_Rows_Are_Closed.rs"]
pub mod The_Default_S2_Rows_Are_Closed;

#[path = "S2Gate/An_Absent_Sequence_Step_Flow_Or_Cell_Is_An_Issue.rs"]
pub mod An_Absent_Sequence_Step_Flow_Or_Cell_Is_An_Issue;

#[path = "S2Gate/A_Stale_Cover_Is_An_Issue.rs"]
pub mod A_Stale_Cover_Is_An_Issue;

#[path = "S2Gate/Run_Reads_The_Five_Tables_And_Reports.rs"]
pub mod Run_Reads_The_Five_Tables_And_Reports;
