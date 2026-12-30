//! # Syntactic::TypeScript::Emit::HTML_Text: escaped HTML text
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: escapes `&`, `<`, `>`, `"` and `'` (as `&#39;`)
//!   through the canonical `Hosted::Escape::HTML::With_Apostrophe::Fn`.
//!
//! ## Limits
//!
//! - Text and quoted attribute values only; raw script/style and URL contexts
//!   remain caller policy.

/// Escape one text node for HTML.
pub fn Fn(Text:&str) -> String {

	Hosted::Escape::HTML::With_Apostrophe::Fn(Text)
}
