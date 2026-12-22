//! # Hosted::TS::Blank: renders an empty line
//!
//! ## Contract
//!
//! - `Fn() -> String`: renders an empty line.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders an empty line.
pub fn Fn() -> String { String::new() }
