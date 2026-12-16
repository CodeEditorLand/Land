//! # Factory: the lexeme expander for Land
//!
//! ## What this is
//!
//! The shared lexicon and the compiler that turns authored Factory-language
//! Rust into ordinary Rust:
//!
//! - `Global` compiles the shared `L!` block (`Source/Definition.rs`) once;
//! - `Local` compiles a crate's own `L! { local V ... }` blocks;
//! - `Expand` walks the rowan lossless CST of an authored file, replaces every
//!   `T!` / `V!` / `M!` call with the ordinary Rust expression its lexicon
//!   names, and prunes the lexeme imports and `L!` blocks;
//! - `Tree` expands a whole authored source directory into an output tree;
//! - `Build` is the one call a crate's `build.rs` makes to expand its source
//!   directory into `$OUT_DIR/Factory/`.
//!
//! The expansion engine lives in `Lexicon`; this crate is the instance plus
//! the file rewrite. There is no proc macro and no binary: Cargo runs the
//! build script, the generated `.rs` is compiled from `OUT_DIR`, so
//! rust-analyzer gives it full type hints, hover, go-to-def and diagnostics,
//! and `Eliminate` sees ordinary AST.
//!
//! ## Why it exists
//!
//! A proc macro hides its expansion from `syn`, `Eliminate` and semantic
//! analysis. Emitting the expansion ahead of time keeps the authored lexeme
//! source compact and the compiled file ordinary.
//!
//! ## What it refuses
//!
//! - An unknown shape or atom, wrong arity or malformed pipe: returned with
//!   the authored path and the lexicon's message.
//! - A lexeme call left inside another macro's token tree: named after the
//!   output is re-parsed.
//! - A syntax error in the authored file: returned with the path.

#![allow(non_snake_case, non_upper_case_globals)]

pub mod Build;

pub mod Expand;

pub mod Global;

pub mod Local;

pub mod Tree;

/// The shared lexicon's reference table, derived from the compiled rows.
pub fn Reference() -> String {
	Global::Fn().Reference()
}
