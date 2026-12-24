//! # Factory tests: authored lexemes expand to ordinary Rust
//!
//! ## Contract
//!
//! - Tests MUST expand authored snippets with `Factory::Expand` and check named
//!   shapes, pipes, local lexemes, declaration parser, provider hook and old
//!   macro examples; S2 domain lexicon is a local fixture.
//! - Expanded tokens MUST be pinned whitespace-normalised with the reference
//!   table, declarations and provider bindings, without a consumer crate.
//!
//! ## Limits
//!
//! - Tests only; no production code.
//! - Wrong chain or wrong accepted shape is a defect.
//!
//! Schema index: declares the category modules `Build`, `Declaration`, `Local`,
//! `Pipe`, `Provider`, `Reference`, `Report`, `Refusal` and `Shape`, and the
//! shared `Support` fixture; each leaf owns one test.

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

#[path = "Library/Build.rs"]
pub mod Build;

#[path = "Library/Declaration.rs"]
pub mod Declaration;

#[path = "Library/Local.rs"]
pub mod Local;

#[path = "Library/Pipe.rs"]
pub mod Pipe;

#[path = "Library/Provider.rs"]
pub mod Provider;

#[path = "Library/Reference.rs"]
pub mod Reference;

#[path = "Library/Report.rs"]
pub mod Report;

#[path = "Library/Refusal.rs"]
pub mod Refusal;

#[path = "Library/Shape.rs"]
pub mod Shape;

mod Support;
