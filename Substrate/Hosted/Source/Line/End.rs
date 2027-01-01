//! # Hosted::Line::End: terminate text with one newline
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: returns `<Text>` followed by one newline.
//!
//! ## Limits
//!
//! - Adds exactly one newline; does not trim or wrap.

/// Returns `Text` followed by one newline.
pub fn Fn(Text: &str) -> String { format!("{Text}\n") }
