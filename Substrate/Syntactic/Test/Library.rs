//! # Syntactic::Test::Library: what the Rust and TypeScript parsers answer and refuse
//!
//! ## Contract
//!
//! - `Syntactic::Rust::Fn::Fn(<Text>)` MUST report language `Rust`, count
//!   top-level `mod`/`struct`/`enum`/`trait`/`fn`/`impl` items (not methods
//!   inside `impl`) and collect import paths.
//! - `Syntactic::TypeScript::Read::Fn::Fn(<Text>)` MUST report language
//!   `TypeScript`, count `function`/`class`/`variable` declarations and collect
//!   import specifiers.
//! - `Syntactic::Fn::Fn(<Path>)` MUST parse a real Element source tree (every
//!   `.rs` file under `Element/Rest/Source`).
//! - Refuses malformed source as `Fault::Parse`, an unknown extension as
//!   `Fault::Unknown(<Extension>)`, and an absent file as `Fault::Missing`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - The real-Element check depends on `Element/Rest/Source` existing beside
//!   the crate; it does not pin exact file counts.
//! - Item counting is top-level only and covers the syntax shapes present in
//!   the fixtures and Rest.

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

//! Schema index: declares the test leaves under `Library/`; each leaf owns one
//! test.

#[path = "Library/Parse.rs"]
pub mod Parse;

#[path = "Library/TypeScript.rs"]
pub mod TypeScript;

#[path = "Library/Support.rs"]
pub mod Support;
