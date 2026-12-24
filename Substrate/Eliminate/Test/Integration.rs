//! # Eliminate::Test::Integration: Eliminate integration test suite
//!
//! ## Contract
//!
//! - Declares one sub-module per test group under `Integration/`; each asserts
//!   the transformed output equals the expected string and compiles the
//!   transformed snippet with `rustc --edition=2024 --crate-type=lib` (skipped
//!   with `SKIP_COMPILE=1`), so output is valid Rust, not only AST-equal.
//! - `transform(Source:&str) -> String`: run `Transform::Apply::Preserve::Fn`
//!   with default options and normalise the output, falling back to the
//!   normalised original when no transformation was applied.
//! - `Compile(Code:&str, Label:&str)`: compile `Code` and panic on failure
//!   unless `SKIP_COMPILE=1`.
//! - Refuses a snippet that fails to compile or diverges from the expected
//!   string (mechanism: `assert_eq!` and the `panic!` in `Compile`).
//!
//! ## Limits
//!
//! - Does not run the compile step without `rustc` in `PATH` unless
//!   `SKIP_COMPILE=1`.
//! - Keeps the scratch directory when compilation fails, so the source rustc
//!   saw survives the panic.
//!
//! Test harness: Integration declares the test sub-modules and the shared
//! transform and compile helpers.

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

//! Schema index: declares the test leaves under `Integration/`; each leaf owns
//! one test.

#[path = "Integration/BinaryParens.rs"]
mod BinaryParens;

#[path = "Integration/Literal.rs"]
mod Literal;

#[path = "Integration/Chaining.rs"]
mod Chaining;

#[path = "Integration/Control.rs"]
mod Control;

#[path = "Integration/Kept.rs"]
mod Kept;

#[path = "Integration/Support.rs"]
pub mod Support;
