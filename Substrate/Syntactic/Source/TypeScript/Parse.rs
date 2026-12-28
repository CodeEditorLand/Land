//! # Syntactic::TypeScript::Parse: the one OXC parse boundary
//!
//! ## Contract
//!
//! - `Fn::Fn`, `Tokens::Fn` and `File::Fn` MUST be the one OXC `Parser::new`
//!   boundary; `Diagnostics::Fn` MUST be the one diagnostic-to-string
//!   projection.
//! - `Expression::Fn` MUST be the one OXC expression parse boundary, and
//!   `Report::Fn`/`Report::Diagnostics` the structured diagnostic projection
//!   over the same OXC diagnostics.
//! - `Type::Fn` MUST be the one type-text parse boundary; OXC 0.163 has no
//!   public single-type parser, so the shared `type __Tail = <Text>;` wrapper
//!   is the documented residual and every type-text caller goes through it.
//! - An unknown file extension keeps the historical unambiguous JavaScript
//!   fallback in `File::Fn`.
//!
//! ## Limits
//!
//! - Parse only; no type checking or program graph.

pub mod Diagnostics;

pub mod Diagnostic;

pub mod Expression;

pub mod File;

pub mod Fn;

pub mod Report;

pub mod Tokens;

pub mod Type;
