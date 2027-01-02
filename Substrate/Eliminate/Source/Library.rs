//! # Eliminate: inline single-use Rust and TypeScript bindings, reduce single-return bodies, lazify default imports and inline default-export initialisers in source text
//!
//! ## Contract
//!
//! - `Stage::Source::Fn(Source:&str, FilePath:&str,
//!   Options:&Contract::Options::ContractOptionsRow) ->
//!   Contract::Result::ContractResultType<Option<String>>`: the one entry point
//!   an emitter calls on the text it is about to write; dispatches on the file
//!   extension to `Transform::Apply::Preserve::Fn` for Rust and
//!   `Stage::TypeScript::Fn::Fn` for scripts (single-use inlining, single-return
//!   reduction, lazy default import conversion and default-export initialiser
//!   inlining); `Stage::TypeScript::Propagate` owns the workspace-wide async
//!   caller propagation of promoted exports and `Maintain`'s Eliminate verb
//!   owns the tree walk around it.
//! - `MUST` inline only a binding read exactly once that passes the safety
//!   predicates: small, free of `unsafe`, with every free variable live at the
//!   use site, evaluated before earlier effects, and not moved past another
//!   statement unless its initialiser is pure (mechanism:
//!   `Transform::Decide::Eligible`, `Transform::Analyze::Splice`).
//! - `MUST` keep a non-pure initialiser out of a loop or closure body, and a
//!   closure capture to a literal or bare path (mechanism:
//!   `Transform::Decide::Eligible`).
//! - `MUST` preserve every byte the default path does not rewrite (mechanism:
//!   `Transform::Apply::Preserve`).
//!
//! ## Limits
//!
//! - Text only: no filesystem walk, no formatter, no printing; `Maintain`'s
//!   `Eliminate` verb owns those around this library.
//! - The script path does not type-check unless a validator is supplied through
//!   `Stage::TypeScript::Checked::Fn`; `Stage::Source::Fn` and
//!   `Stage::TypeScript::Fn::Fn` accept without the error-count guard.
//!
//! Because: an emitter that runs `Stage::Source::Fn` on its own output before
//! writing emits already-inlined text, so the generated trees never need a
//! post-hoc tree-wide pass.
//!
//! - `Stage::Emit::Write`/`Stage::Emit::Write_Checked::Fn` is the one write
//!   stage: inline, format, type-check `.ts` through the shared tsrs gate,
//!   bytes changed; `Contract::Language::ContractLanguage` is the one extension
//!   table.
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

pub mod Carrier;

pub mod Contract;

pub mod Fallback;

pub mod Stage;

pub mod Transform;