//! # Hosted::Rust::Quote: one escaped Rust string literal
//!
//! ## Contract
//!
//! - `Fn(<Value>) -> String`: one Rust string literal, escaped.
//! - `MUST` escape the body through `Escape::Rust::Fn` (mechanism: `format!`).
//!
//! ## Limits
//!
//! - Adds the surrounding double quotes; the value is not validated as UTF-8
//!   beyond what Rust strings already guarantee.

/// Renders one Rust string literal, escaped.
pub fn Fn(Value:&str) -> String {

	format!("\"{}\"", crate::Escape::Rust::Fn(Value))
}
