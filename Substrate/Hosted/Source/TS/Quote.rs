//! # Hosted::TS::Quote: renders a string as a JSON/TypeScript string literal
//!
//! ## Contract
//!
//! - `Fn(<Value>) -> String`: renders a string as a JSON/TypeScript string
//!   literal.
//!
//! ## Limits
//!
//! - Delegates to `serde_json::to_string` and falls back to an empty string on
//!   failure.

/// Renders a string as a JSON/TypeScript string literal.
pub fn Fn(Value:&str) -> String {

	serde_json::to_string(Value).unwrap_or_else(|_| "\"\"".to_string())
}
