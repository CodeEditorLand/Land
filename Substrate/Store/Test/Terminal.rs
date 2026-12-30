//! # LibraryStore::Test::Terminal: terminal rows and the exit boundary check
//!
//! ## Contract
//!
//! - `Every_Exit_Is_Modelled::Fn(<Store>)` MUST report each exit-shaped call
//!   site in Mountain, Cocoon and SideCar that no `Terminal` row's `Trigger`
//!   names, with the `path:line` subject and `Error` severity, and MUST clear
//!   the diagnostic when a row names that exact trigger.
//! - `Every_Exit_Is_Modelled::Fn` MUST skip `//` comment lines, `/Generated/`
//!   paths and `Binary/Shutdown/Exit.rs`; `Is_Exit_Shaped` MUST recognise the
//!   fixed exit-shaped call patterns.
//! - `Terminal::Validate` and `Terminal::Write` MUST refuse a row without an
//!   id, owner, kind, trigger or gate or with an empty cleanup step, and
//!   `Terminal_Consistent` MUST report a malformed stored row.
//! - `Terminal::Defaults()` triggers MUST be unique and resolve to a non-empty
//!   line in the live Land tree; every row except the hard-kill boundary MUST
//!   point at an exit-shaped call line.
//!
//! ## Limits
//!
//! - Exit-site tests use scratch fixture trees under a temporary directory; the
//!   defaults test reads the live repository source but never writes it.
//! - The scanner is a line scan, not a parser.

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

#[path = "Terminal/an_unmodelled_exit_is_reported_at_its_path_and_line.rs"]
pub mod an_unmodelled_exit_is_reported_at_its_path_and_line;

#[path = "Terminal/a_matching_terminal_trigger_clears_the_diagnostic.rs"]
pub mod a_matching_terminal_trigger_clears_the_diagnostic;

#[path = "Terminal/comments_generated_paths_and_shutdown_exit_are_skipped.rs"]
pub mod comments_generated_paths_and_shutdown_exit_are_skipped;

#[path = "Terminal/cocoon_exit_sites_are_scanned_and_modelled.rs"]
pub mod cocoon_exit_sites_are_scanned_and_modelled;

#[path = "Terminal/malformed_terminal_rows_fail_terminal_consistent.rs"]
pub mod malformed_terminal_rows_fail_terminal_consistent;

#[path = "Terminal/default_terminal_triggers_resolve_to_live_source_lines.rs"]
pub mod default_terminal_triggers_resolve_to_live_source_lines;
