//! # Hosted::Escape::HTML: HTML entity escaping
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: escapes `&`, `<`, `>` and `"` as `&amp;`, `&lt;`,
//!   `&gt;` and `&quot;`.
//! - `MUST` escape `&` before the other characters so an entity is not
//!   double-escaped (mechanism: `&` is replaced first).
//!
//! ## Limits
//!
//! - Does not escape `'`.
//! - Does not validate the input as HTML; it escapes text only.

/// Escapes HTML special characters in text.
pub fn Fn(Text:&str) -> String {

	Text.replace('&', "&amp;")
		.replace('<', "&lt;")
		.replace('>', "&gt;")
		.replace('"', "&quot;")
}
