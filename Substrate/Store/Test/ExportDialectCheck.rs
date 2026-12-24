//! # LibraryStore::Test::ExportDialectCheck: every export names a declared dialect operation
//!
//! ## Contract
//!
//! - `Check::Run::Fn` MUST report no `Every_Export_Has_A_Dialect` diagnostic
//!   for an export whose dialect row exists and declares its operation, and
//!   MUST report one for an unknown dialect and one for an undeclared
//!   operation.
//!
//! ## Limits
//!
//! - One scratch store, one dialect row and one export row at a time; no
//!   Element or Exchange resolution is exercised.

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

#[path = "ExportDialectCheck/an_export_must_name_a_declared_dialect_operation.rs"]
pub mod an_export_must_name_a_declared_dialect_operation;
