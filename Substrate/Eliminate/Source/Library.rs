//! # Eliminate: inline single-use Rust and TypeScript bindings in source text
//!
//! ## Contract
//!
//! - `Source::Fn(Source:&str, FilePath:&str, Options:&Options::Struct) ->
//!   Result::Type<Option<String>>`: the one entry point an emitter calls on the
//!   text it is about to write; dispatches on the file extension to
//!   `Transform::Preserve::Fn` for Rust and `TypeScript::Fn` for scripts.
//! - `MUST` inline only a binding read exactly once that passes the safety
//!   predicates: small, free of `unsafe`, with every free variable live at the
//!   use site, evaluated before earlier effects, and not moved past another
//!   statement unless its initialiser is pure (mechanism:
//!   `Transform::Eligible`, `Transform::Splice`).
//! - `MUST` keep a non-pure initialiser out of a loop or closure body, and a
//!   closure capture to a literal or bare path (mechanism:
//!   `Transform::Eligible`).
//! - `MUST` preserve every byte the default path does not rewrite (mechanism:
//!   `Transform::Preserve`).
//!
//! ## Limits
//!
//! - Text only: no filesystem walk, no formatter, no printing; `Maintain`'s
//!   `Eliminate` verb owns those around this library.
//! - The script path does not type-check unless a validator is supplied through
//!   `TypeScript::Checked`; `Source::Fn` and `TypeScript::Fn` accept without
//!   the error-count guard.
//!
//! Because: an emitter that runs `Source::Fn` on its own output before writing
//! emits already-inlined text, so the generated trees never need a post-hoc
//! tree-wide pass.
//!
//! - `Emit::Write`/`Write_Checked` is the one write stage: inline, format,
//!   type-check `.ts` through the shared tsrs gate, bytes changed;
//!   `Language::Of` is the one extension table.
//!
//! Schema index: `Eliminate` declares the single-use inliner.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
)]

pub mod Emit;

pub mod Error;

pub mod Language;

pub mod Fallback;

pub mod Options;

pub mod Result;

pub mod Source;

pub mod Transform;

pub mod TypeScript;
