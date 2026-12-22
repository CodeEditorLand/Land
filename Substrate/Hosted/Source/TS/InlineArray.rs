//! # Hosted::TS::InlineArray: renders an inline array literal [1, 2]
//!
//! ## Contract
//!
//! - `Fn(<Items>) -> String`: renders an inline array literal `[1, 2]`.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders an inline array literal `[1, 2]`.
pub fn Fn(Items:&[String]) -> String { format!("[{}]", Items.join(", ")) }
