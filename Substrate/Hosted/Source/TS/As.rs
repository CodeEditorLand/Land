//! # Hosted::TS::As: renders a type assertion Value as Type
//!
//! ## Contract
//!
//! - `Fn(<Value>, <Type>) -> String`: renders a type assertion `Value as Type`.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders a type assertion `Value as Type`.
pub fn Fn(Value:&str, Type:&str) -> String { format!("{Value} as {Type}") }
