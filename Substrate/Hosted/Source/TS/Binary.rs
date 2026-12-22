//! # Hosted::TS::Binary: renders a binary expression Left Operator Right
//!
//! ## Contract
//!
//! - `Fn(<Left>, <Operator>, <Right>) -> String`: renders a binary expression
//!   `Left Operator Right`.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders a binary expression `Left Operator Right`.
pub fn Fn(Left:&str, Operator:&str, Right:&str) -> String {

	format!("{Left} {Operator} {Right}")
}
