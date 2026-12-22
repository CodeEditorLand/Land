//! # Hosted::TS::Member: renders a member access expression Target.Name
//!
//! ## Contract
//!
//! - `Fn(<Target>, <Name>) -> String`: renders a member access expression
//!   `Target.Name`.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders a member access expression `Target.Name`.
pub fn Fn(Target:&str, Name:&str) -> String { format!("{Target}.{Name}") }
