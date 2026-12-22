//! # Hosted::TS::Null: renders the null literal
//!
//! ## Contract
//!
//! - `Fn() -> String`: renders the `null` literal.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders the `null` literal.
pub fn Fn() -> String { "null".to_string() }
