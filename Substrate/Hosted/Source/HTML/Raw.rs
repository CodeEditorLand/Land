//! # Hosted::HTML::Elements::Raw: trusted raw markup
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: trusted markup content.
//!
//! ## Limits
//!
//! - Performs no escaping; the caller guarantees the markup is safe.

/// Trusted raw markup content.
pub fn Fn(Text: &str) -> String { Text.to_string() }
