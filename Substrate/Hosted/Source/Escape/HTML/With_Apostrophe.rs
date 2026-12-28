//! # Hosted::Escape::HTML::With_Apostrophe: HTML escaping including `'`
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: escapes `&`, `<`, `>`, `"` and `'` as `&amp;`,
//!   `&lt;`, `&gt;`, `&quot;` and `&#39;` using the spellings in
//!   `super::Entity`.
//!
//! ## Limits
//!
//! - Intended for HTML text nodes and quoted attribute values; it does not
//!   validate markup or escape URL, event-handler or raw script contexts.

/// Escapes the five HTML metacharacters, including `'` as `&#39;`.
pub fn Fn(Text:&str) -> String {

	let mut Out = String::with_capacity(Text.len());

	for Each in Text.chars() {
		match super::Entity::Fn(Each) {
			Some(Entity) => Out.push_str(Entity),

			None => Out.push(Each),
		}
	}

	Out
}
