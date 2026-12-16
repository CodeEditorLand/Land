//! # Factory: the domain-neutral lexeme language and expander
//!
//! ## What this is
//!
//! A generic surface language for declaring and expanding code. It knows
//! lexemes, shapes, atoms, pipes, templates, local lexicons, declarations,
//! providers and targets - never a particular project, editor, database or
//! consumer:
//!
//! - `Global` compiles the shared `L!` block (`Source/Definition.rs`) once;
//! - `Local` compiles a crate's own `L! { local ... }` blocks;
//! - `Expand` rewrites the proc-macro2 token stream of an authored file, replaces every
//!   lexeme call with the ordinary Rust expression its lexicon names, resolves
//!   build-time `Bind` values through a `Provider`, and prunes the lexeme
//!   imports and `L!` blocks;
//! - `Declaration` parses generic `Declare! { Kind Name { Field: value } }`
//!   blocks into owned records for a consumer to map;
//! - `Provider` is the generic build-time value hook;
//! - `Tree` expands a whole authored source directory into an output tree;
//! - `Build` is the one call a crate's `build.rs` makes to expand its source
//!   directory into `$OUT_DIR/Factory/`.
//!
//! The expansion engine lives in `Lexicon`; this crate is the shared instance,
//! the generic surface and the file rewrite. A proc-macro face lives in
//! `Factory/Macro`; Cargo-driven code generation is `Build`/`Tree`.
//!
//! ## Why it exists
//!
//! A generic language kernel lets a project state its code in declarations and
//! lexemes while keeping the expanded output ordinary Rust (or another target),
//! with type checking, hover, go-to-definition and tooling supplied by that
//! target's existing compiler. Domain concepts belong in the consumer's local
//! lexicon, declarations and provider, not here.
//!
//! ## What it refuses
//!
//! - An unknown shape or atom, wrong arity or malformed pipe: returned with the
//!   authored path and the lexicon's message.
//! - A `Bind` without a provider value: refused by key.
//! - A malformed declaration: refused with the expected shape.
//! - A lexeme call left inside another macro's token tree: named after the
//!   output is re-parsed.
//! - A syntax error in the authored file: returned with the path.

#![allow(non_snake_case, non_upper_case_globals)]

pub mod Build;

pub mod Declaration;

pub mod Expand;

pub mod Global;

pub mod Local;

pub mod Provider;

pub mod Tree;

/// The shared lexicon's reference table, derived from the compiled rows.
pub fn Reference() -> String { Global::Fn().Reference() }
