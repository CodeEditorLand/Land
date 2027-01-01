//! # Hosted::Escape::XML: XML predefined-entity escaping
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: escapes `&`, `<`, `>`, `"` and `'` as `&amp;`,
//!   `&lt;`, `&gt;`, `&quot;` and `&apos;`, reusing `HTML::Entity` for the four
//!   shared spellings.
//! - `MUST` escape `&` first so an entity is not double-escaped.
//!
//! ## Limits
//!
//! - The five predefined XML entities only: does not validate XML or escape
//!   control characters. HTML prose that must leave `'` alone uses
//!   `super::HTML::Fn` instead.

/// Escapes the five XML predefined entities in text or attribute values.
pub fn Fn(Text: &str) -> String {
	use crate::Escape::HTML::Entity;

	let mut Out = String::with_capacity(Text.len());

	for Each in Text.chars() {
		match Each {
			'&' => Out.push_str(Entity::Ampersand),

			'<' => Out.push_str(Entity::Less_Than),

			'>' => Out.push_str(Entity::Greater_Than),

			'"' => Out.push_str(Entity::Quote),

			'\'' => Out.push_str("&apos;"),

			Each => Out.push(Each),
		}
	}

	Out
}
