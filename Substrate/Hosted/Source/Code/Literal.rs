//! # Hosted::Code::Literal: one quoted Rust string literal
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: returns one double-quoted Rust string literal
//!   whose body is escaped through `Hosted::Escape::Rust::Fn` (quotes,
//!   backslashes, newline, CR, tab and every control character below 0x20).
//! - `MUST` route every first-party Rust string literal through this leaf or
//!   `Hosted::Escape::Rust::Fn`; no local Rust escaper is added beside it.
//!
//! ## Limits
//!
//! - String literals only; byte strings, raw strings and character literals are
//!   not produced.

/// Quote and escape one Rust string literal.
pub fn Fn(Text:&str) -> String { format!("\"{}\"", crate::Escape::Rust::Fn(Text)) }