//! # Syntactic: one source file, one summary
//!
//! ## Contract
//!
//! - `Fn::Fn(<Path>)` MUST parse TypeScript with OXC and Rust with syn and
//!   return declarations/imports in one shape.
//! - `TypeScript::SourceType::Fn::Fn`/`From_Extension::Fn` MUST be the one
//!   extension-to-`SourceType` mapping, and
//!   `TypeScript::Parse::Fn::Fn`/`File::Fn`/`Tokens::Fn` the one OXC parse
//!   boundary, `Parse::Expression::Fn` the one OXC expression parse boundary,
//!   and `Parse::Diagnostics::Fn`/`Parse::Report::Fn` the one diagnostic
//!   boundary every Element calls.
//! - `Text::Patch` MUST be the one validated span-edit engine;
//!   `TypeScript::Rewrite` MUST parse once, locate nodes through OXC and apply
//!   only validated span edits; `TypeScript::Emit` MUST render strings,
//!   expressions, programs, JSON, CSS string literals and HTML through the
//!   existing OXC/serde_json/lightningcss crates; `TypeScript::Bind` MUST be
//!   the one OXC binding pass for build-time compiled scripts;
//!   `TypeScript::Traverse` MUST re-export OXC's visitors rather than add a
//!   parallel walker.
//! - `TypeScript::Oxc` MUST be the one raw-toolkit re-export boundary for OXC
//!   AST/allocator/span/semantic/syntax/codegen/parser/transformer,
//!   `lightningcss` and tsrs items, preserving upstream type identity; no
//!   Element imports `oxc_*`, `tsrs_*` or `lightningcss` directly (the Maintain
//!   `oxc-facade` validator ratchets direct imports).
//! - An unknown extension MUST be refused, never guessed.
//! - A file that does not parse or is missing MUST be reported, never treated
//!   as empty source.
//!
//! ## Limits
//!
//! - `Fn::Fn` reads source only; no type checking, no execution, no project
//!   graph. `TypeScript::Validate` is the one shared tsrs type-check gate for
//!   generated TypeScript.
//! - `Rewrite` handles span-level node rewrites; `TypeScript::Machine` owns
//!   typed declaration/value/type/module generation. `Emit` does not replace
//!   the compiler or bundler and does not resolve modules.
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

pub mod Rename;

pub mod Summary;

pub mod Text;

pub mod TypeScript;
