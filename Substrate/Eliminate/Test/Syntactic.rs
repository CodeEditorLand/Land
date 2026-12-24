//! # Eliminate::Test::Syntactic: Eliminate syntactic test suite
//!
//! ## Contract
//!
//! - `Transform::Apply::Preserve::Fn(<Input>, <Options>) ->
//!   Result<Option<String>>`: returns replacement text when a single-use
//!   binding is inlined and `None` when nothing changes.
//! - `MUST` inline single-use bindings whose initialiser is pure, or an impure
//!   initialiser evaluated first in the following statement and safe to splice
//!   (no escaping borrow, no macro DSL, no free-variable collision), carrying a
//!   type annotation in a typed block; and parenthesise inlined operands where
//!   precedence requires it.
//! - `MUST NOT` inline multi-use, mutable, destructuring, macro-captured,
//!   oversized, `unsafe`, `let ... else`, loop-impure, closure-impure or
//!   reordered bindings.
//! - Refuses an attributed binding when `InlineComments` is false (mechanism:
//!   `Option::None`).
//!
//! ## Limits
//!
//! - Covers representative snippets grouped as `[INLINED]`, `[KEPT]`,
//!   `[SPECIAL]` and `[MOUNTAIN]`, not exhaustive Rust syntax.
//! - Normalises through prettyplease, so whitespace differences are ignored,
//!   and does not compile the snippets.
//! - Nothing at this level: an assertion failure fails the test.
//!
//! Test harness: the test functions and local helpers share the Eliminate
//! transform fixture.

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

//! Schema index: declares the test leaves under `Syntactic/`; each leaf owns
//! one test.

#[path = "Syntactic/Inlined.rs"]
pub mod Inlined;

#[path = "Syntactic/Kept.rs"]
pub mod Kept;

#[path = "Syntactic/Special.rs"]
pub mod Special;

#[path = "Syntactic/Mountain.rs"]
pub mod Mountain;

#[path = "Syntactic/Support.rs"]
pub mod Support;
