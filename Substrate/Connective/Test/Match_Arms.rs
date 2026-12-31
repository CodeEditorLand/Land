//! # Connective::Test::Match_Arms: hand-written arms must not duplicate table
//! rows
//!
//! ## Contract
//!
//! - `Check_Source(<Source>) -> Vec<Duplicate>` MUST tokenise Rust source,
//!   collect string literals from `Lookup!`/`Trigger!`/`Routes!`/`Keyed!`
//!   `Rows: { ... }` blocks, and report every hand-written match arm literal
//!   that repeats a declared row, with its line and the row's line.
//! - A hand-written arm MUST NOT restate a literal declared in a table; the
//!   duplicate is reported by `Check_Source` and refused by the fixture
//!   negative control `Hand_Written_Arm_Duplicating_A_Row_Is_Refused`.
//! - `Hand_Written_Arm_Duplicating_A_Row_Is_Refused` MUST find both `"x"` and
//!   `"y"`; `Declared_Rows_Without_Hand_Written_Arms_Pass` MUST find none.
//! - Explicit allowlisted duplicates MUST be reported to stdout and MUST NOT
//!   fail the fixture negative control.
//! - The workspace-wide source scan ratchet is owned by Maintain Validate
//!   (follow-up task from task-117), not by an ad-hoc test scan.
//!
//! ## Limits
//!
//! - The tokenizer is approximate: it handles line/block comments, raw and byte
//!   strings, chars, identifiers, numbers and punctuation, not full Rust
//!   grammar.
//! - It checks only string-literal match patterns at arm start; guards and
//!   complex patterns are recognised only as far as `At_Arrow` allows.
//!
//! Because: a key literal belongs in one place per file, so a hand-written arm
//! beside a declared row is drift.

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

//! Schema index: declares the test leaves under `Match_Arms/`; each leaf owns
//! one test.

#[path = "Match_Arms/Hand_Written_Arm_Duplicating_A_Row_Is_Refused.rs"]
pub mod Hand_Written_Arm_Duplicating_A_Row_Is_Refused;

#[path = "Match_Arms/Declared_Rows_Without_Hand_Written_Arms_Pass.rs"]
pub mod Declared_Rows_Without_Hand_Written_Arms_Pass;

#[path = "Match_Arms/Support.rs"]
pub mod Support;
