//! # Hosted::Rust::Blank: the empty line
//!
//! ## Contract
//!
//! - `Fn() -> String`: the empty line.
//! - `MUST` return an empty string (mechanism: `String::new`).
//!
//! ## Limits
//!
//! - Exists so callers compose blank lines as nodes instead of string
//!   literals.

/// Renders the empty line.
pub fn Fn() -> String { String::new() }
