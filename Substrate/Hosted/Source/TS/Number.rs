//! # Hosted::TS::Number: renders an unsigned decimal literal
//!
//! ## Contract
//!
//! - `Fn(<Value>) -> String`: renders an unsigned decimal literal.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders an unsigned decimal literal.
pub fn Fn(Value:usize) -> String { Value.to_string() }
