//! # Hosted::HTML::Elements::Text: escaped text content
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: escaped text content through `Escape::HTML`.
//!
//! ## Limits
//!
//! - Escapes only through `Escape::HTML`.

/// Escaped text content through `Escape::HTML`.
pub fn Fn(Text: &str) -> String { crate::Escape::HTML::Fn(Text) }
