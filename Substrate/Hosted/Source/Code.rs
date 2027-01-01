//! # Hosted::Code: Rust source rendering and const reading (quote + syn)
//!
//! ## Contract
//!
//! - Declares the leaves: `Render` (tokens under a header comment), `Pretty`
//!   (tolerant syn + prettyplease formatting), `Try_Pretty` (strict syn::parse2
//!   + prettyplease, hard error on parse failure), `Literal` (quoted Rust
//!     string
//!   literal via `Hosted::Escape::Rust`), `Pool`/`Table` (quote! `STRINGS`
//! pool,   packed columns, `const fn Text`/`Build_*` and deterministic row
//! sort),   `Ident` (call-site identifier), `EnvKey` (namespace match),
//! `EnvKeys`   (literal env keys read), `Const` (top-level string const) and
//! `Parse`   (read and parse one Rust file).
//! - `MUST` emit through this module, never build Rust source with `format!` or
//!   `.push_str` (mechanism: every emitter composes these leaves).
//! - `MUST` use `Try_Pretty` (strict) or `Store::Build::Emit::Render`/
//!   `Render_Header` for generated executable Rust source; `Pretty` only keeps
//!   the documented fallback for callers that accept rendered tokens on parse
//!   failure.
//! - `MUST` fall back to `Render::Fn` when `Pretty::Fn` cannot parse a complete
//!   Rust file (mechanism: `match` on the parse).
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

pub mod Literal;

pub mod Parse;

pub mod Pool;

pub mod Pretty;

pub mod Render;

pub mod Table;

pub mod Try_Pretty;
