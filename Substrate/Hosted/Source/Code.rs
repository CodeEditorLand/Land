//! # Hosted::Code: Rust source rendering and const reading (quote + syn)
//!
//! ## Contract
//!
//! - Declares the leaves: `Render` (tokens under a header comment), `Pretty`
//!   (syn + prettyplease formatting), `Ident` (call-site identifier), `EnvKey`
//!   (namespace match), `EnvKeys` (literal env keys read), `Const` (top-level
//!   string const) and `Parse` (read and parse one Rust file).
//! - `MUST` emit through this module, never build Rust source with `format!`
//!   (mechanism: every emitter composes these leaves).
//! - `MUST` fall back to `Render::Fn` when `Pretty::Fn` cannot parse a
//!   complete Rust file (mechanism: `match` on the parse).
//!
//! ## Limits
//!
//! - `EnvKeys` is textual (marker scan), not AST-based; computed keys and
//!   aliases are not seen.
//! - `Const` reads top-level items only; nested modules and `static` are not
//!   searched.
//!
//! Schema index: `Code` declares its child modules.

pub mod Const;

pub mod EnvKey;

pub mod EnvKeys;

pub mod Ident;

pub mod Parse;

pub mod Pretty;

pub mod Render;
