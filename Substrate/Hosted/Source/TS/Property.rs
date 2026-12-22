//! # Hosted::TS::Property: renders one object property Name: Value
//!
//! ## Contract
//!
//! - `Fn(<Name>, <Value>) -> String`: renders one object property `Name:
//!   Value`.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders one object property `Name: Value`.
pub fn Fn(Name:&str, Value:&str) -> String { format!("{Name}: {Value}") }
