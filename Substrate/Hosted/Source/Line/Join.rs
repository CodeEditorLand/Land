//! # Hosted::Line::Join: join lines with one newline
//!
//! ## Contract
//!
//! - `Fn(<Lines>) -> String`: joins lines with one newline.
//!
//! ## Limits
//!
//! - No trailing whitespace is trimmed and no line is wrapped.

/// Joins lines with one newline.
pub fn Fn(Lines: &[String]) -> String { Lines.join("\n") }
