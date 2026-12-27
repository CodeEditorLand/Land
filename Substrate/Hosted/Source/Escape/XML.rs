//! # Hosted::Escape::XML: XML predefined-entity escaping
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: escapes `&`, `<`, `>`, `"` and `'` as `&amp;`,
//!   `&lt;`, `&gt;`, `&quot;` and `&apos;`.
//! - `MUST` escape `&` first so an entity is not double-escaped.
//!
//! ## Limits
//!
//! - The five predefined XML entities only: does not validate XML or escape
//!   control characters. HTML prose that must leave `'` alone uses
//!   `super::HTML::Fn` instead.

/// Escapes the five XML predefined entities in text or attribute values.
pub fn Fn(Text:&str) -> String {
	Text.replace('&', "&amp;")
		.replace('<', "&lt;")
		.replace('>', "&gt;")
		.replace('"', "&quot;")
		.replace('\'', "&apos;")
}
