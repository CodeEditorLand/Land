//! # Hosted::TS::Undefined: renders the undefined literal
//!
//! ## Contract
//!
//! - `Fn() -> String`: renders the `undefined` literal.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders the `undefined` literal.
pub fn Fn() -> String { "undefined".to_string() }
