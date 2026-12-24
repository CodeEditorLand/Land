//! # Operational::Test::Reduce: pure in-memory reducers over record lists
//!
//! ## Contract
//!
//! - `By_Key::Fn` MUST sort rows by key, keep one row per key (the first in
//!   the sorted order) and MUST be deterministic for the same input rows.
//! - `Referrers::Fn` MUST count distinct referrer files, excluding the
//!   declaring file, regardless of duplicate entries in the input.
//!
//! ## Limits
//!
//! - In-memory only; no I/O, store rows or map type from the caller.
//! - Covers the listed keys and duplicate/referrer cases only.
//!
//! Because: the reducers define fact ordering and referrer counts, so dedup
//! and the declaring-file exclusion are their contract.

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

#[path = "Reduce/By_Key_Is_Deterministic_And_Handles_Empty.rs"]
mod By_Key_Is_Deterministic_And_Handles_Empty;

#[path = "Reduce/By_Key_Sorts_And_Dedups_By_Key.rs"]
mod By_Key_Sorts_And_Dedups_By_Key;

#[path = "Reduce/Referrers_Counts_Distinct_Files_Excluding_Own.rs"]
mod Referrers_Counts_Distinct_Files_Excluding_Own;

#[path = "Reduce/Referrers_Handles_Empty_And_Own_Only.rs"]
mod Referrers_Handles_Empty_And_Own_Only;
