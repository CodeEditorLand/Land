//! # Hosted::Template: deterministic placeholder rendering for generators
//!
//! ## Contract
//!
//! - `Mode::TemplateModeEnum`: the escaping context for substituted values - `Raw`, `Rust`
//!   or `JSON`. TypeScript/JavaScript string and template-quasi escaping stays
//!   with the existing OXC-backed `Syntactic::TypeScript::Emit::{String,
//!   Template}` owner; TypeScript generators compose `Raw` placeholders with
//!   those emitters.
//! - `Substitute::Fn(<Template>, <Values>) -> Result<String, String>`: resolves
//!   every `{{Name}}` hole as a canonical `Carrier::Placeholder` row in one
//!   left-to-right pass; `Name` is ASCII-trimmed and limited to
//!   `[A-Za-z0-9_.-]`. Unknown, empty or malformed holes and an unclosed `{{`
//!   are refused with the hole and byte offset; inserted values are never
//!   rescanned. No local placeholder struct exists.
//! - `Escape::Fn(<Mode>, <Text>) -> String`: `Raw` copies; `Rust` escapes a
//!   Rust string-literal body (`Hosted::Escape::Rust::Fn`); `JSON` escapes a
//!   JSON string body (no surrounding quotes).
//! - `Render::Fn(<Template>, <Values>, <Mode>) -> Result<String, String>`:
//!   escapes each value with `Escape` and substitutes through `Substitute`.
//! - `Certificate::Fn(<Template>, <Values>) -> Result<String, String>`: renders
//!   with `JSON` escaping and guarantees exactly one trailing newline.
//! - `Indent::Fn(<Text>, <Prefix>) -> String`: prefixes every non-empty line
//!   with `<Prefix>` and keeps the trailing newline.
//! - `MUST` be deterministic: the same template, values and mode produce the
//!   same bytes; no timestamps, hashing or environment reads.
//!
//! ## Limits
//!
//! - Placeholder values are plain text; there are no conditionals, loops,
//!   filters or partials. Generators that need structured code build typed ASTs
//!   (for example `Syntactic::TypeScript::Machine`).
//! - TypeScript/JavaScript escaping is not reimplemented here: it is owned by
//!   `Syntactic::TypeScript::Emit::{String, Template}` through OXC codegen.
//! - `Indent` prefixes non-empty lines only; it does not trim or reflow.

pub mod Certificate;

pub mod Escape;

pub mod Indent;

pub mod Mode;

pub mod Render;

pub mod Substitute;
