//! # store: the binary entry point
//!
//! ## Contract
//!
//! - `main()`: parses the PascalCase verb surface with
//!   `CLI::Root::CLIRootRow::parse` and dispatches through `CLI::Run::Fn`.
//! - `MUST` print a dispatch error to standard error and exit non-zero.
//! - `MUST NOT` keep a second verb table, mode detection or dispatcher.
//!
//! ## Limits
//!
//! - Nothing beyond process setup: verb parsing and dispatch live in
//!   `CLI::Run::Fn`.
//!
//! Because: argument parsing and dispatch stay beside the verbs they name.
//!
//! Crate root: `Store` declares the binary entry point only.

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

Hosted::CLI_Main!(CLI);

use LibraryStore::Runtime::CLI;
