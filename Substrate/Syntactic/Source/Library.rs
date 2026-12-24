//! # Syntactic: one source file, one summary
//!
//! ## Contract
//!
//! - `Fn::Fn(<Path>)` MUST parse TypeScript with OXC and Rust with syn and
//!   return declarations/imports in one shape.
//! - `TypeScript::SourceType::Fn::Fn`/`From_Extension::Fn` MUST be the one
//!   extension-to-`SourceType` mapping, and
//!   `TypeScript::Parse::Fn::Fn`/`File::Fn`/`Tokens::Fn` the one OXC parse
//!   boundary and `Parse::Diagnostics::Fn` the one diagnostic boundary every
//!   Element calls.
//! - An unknown extension MUST be refused, never guessed.
//! - A file that does not parse or is missing MUST be reported, never treated
//!   as empty source.
//!
//! ## Limits
//!
//! - `Fn::Fn` reads source only; no type checking, no execution, no project
//!   graph. `TypeScript::Validate` is the one shared tsrs type-check gate for
//!   generated TypeScript.
//! - Two parsers, one summary; each Element depends on this crate rather than
//!   rolling its own scan.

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

#[macro_use]
pub mod Template;

pub mod Fault;

pub mod Fn;

pub mod Rust;

pub mod Summary;

pub mod TypeScript;
