//! # Hosted::TS::Paren: renders a parenthesised expression (Value)
//!
//! ## Contract
//!
//! - `Fn(<Value>) -> String`: renders a parenthesised expression `(Value)`.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders a parenthesised expression `(Value)`.
pub fn Fn(Value:&str) -> String { format!("({Value})") }
