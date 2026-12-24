//! # Composite::Test::Closure: dependency and catalogue closure gate
//!
//! ## Contract
//!
//! - Composite's `[dependencies]` MUST be exactly `Evidential`, `Kernel` and
//!   `bbtree`; any other entry MUST fail `Dependencies_Are_The_Minimal_Closure`
//!   (mechanism: `assert_eq!` over the parsed manifest).
//! - `Catalogue::Validate::Fn()` MUST return `Ok(())` and
//!   `Catalogue::Lookup::Count::Fn()` MUST be 48.
//! - The manifest reader MUST fail the test when `Cargo.toml` is missing or has
//!   no `[dependencies]` section (mechanism: `expect`).
//!
//! ## Limits
//!
//! - Parses only the `[dependencies]` section of the crate manifest; it does
//!   not inspect `[dev-dependencies]`, `[build-dependencies]` or workspace
//!   inheritance.
//! - It does not scan source imports for product crate names despite the
//!   historical note in this file; the dependency list is the enforced gate.
//!
//! Because: Composite sits below the product Elements and its closure must stay
//! minimal.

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

//! Schema index: declares the test leaves under `Closure/`; each leaf owns one
//! test.

#[path = "Closure/Dependencies_Are_The_Minimal_Closure.rs"]
pub mod Dependencies_Are_The_Minimal_Closure;

#[path = "Closure/Catalogue_Is_Valid_And_Complete.rs"]
pub mod Catalogue_Is_Valid_And_Complete;

#[path = "Closure/Support.rs"]
pub mod Support;
