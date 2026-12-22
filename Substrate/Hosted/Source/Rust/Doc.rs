//! # Hosted::Rust::Doc: one doc-comment line
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: `/// <Text>`.
//! - `MUST` prefix with `/// ` (mechanism: `format!`).
//!
//! ## Limits
//!
//! - Single line only; it does not split or wrap `Text`.

/// Renders one doc-comment line.
pub fn Fn(Text:&str) -> String { format!("/// {Text}") }
