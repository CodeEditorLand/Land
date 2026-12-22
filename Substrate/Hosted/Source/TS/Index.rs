//! # Hosted::TS::Index: renders an index access expression Target[Key]
//!
//! ## Contract
//!
//! - `Fn(<Target>, <Key>) -> String`: renders an index access expression
//!   `Target[Key]`.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders an index access expression `Target[Key]`.
pub fn Fn(Target:&str, Key:&str) -> String { format!("{Target}[{Key}]") }
