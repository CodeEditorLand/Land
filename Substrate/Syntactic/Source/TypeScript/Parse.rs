//! # Syntactic::TypeScript::Parse: the one OXC parse boundary
//!
//! ## Contract
//!
//! - `Fn::Fn`, `Tokens::Fn` and `File::Fn` MUST be the one OXC `Parser::new`
//!   boundary; `Diagnostics::Fn` MUST be the one diagnostic-to-string
//!   projection.
//! - An unknown file extension keeps the historical unambiguous JavaScript
//!   fallback in `File::Fn`.
//!
//! ## Limits
//!
//! - Parse only; no type checking or program graph.

pub mod Diagnostics;

pub mod File;

pub mod Fn;

pub mod Tokens;
