//! # Hosted::Escape::HTML: HTML entity escaping
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: escapes `&`, `<`, `>` and `"` as `&amp;`, `&lt;`,
//!   `&gt;` and `&quot;` in one pass using the spellings in `Entity`.
//! - `With_Apostrophe::Fn(<Text>) -> String`: the same five-character escape
//!   including `'` as `&#39;` for HTML text nodes and quoted attributes.
//! - `Entity` owns the canonical entity spellings; callers that need only part
//!   of the HTML escape set read `Entity::Ampersand`, `Entity::Less_Than`,
//!   `Entity::Greater_Than`, `Entity::Quote` and `Entity::Apostrophe` instead
//!   of repeating the entity text.
//!
//! ## Limits
//!
//! - Does not escape `'`.
//! - Does not validate the input as HTML; it escapes text only.

pub mod Entity;

pub mod With_Apostrophe;

/// Escapes HTML special characters in text.
pub fn Fn(Text: &str) -> String {
	let mut Out = String::with_capacity(Text.len());

	for Each in Text.chars() {
		match Each {
			'&' => Out.push_str(Entity::Ampersand),

			'<' => Out.push_str(Entity::Less_Than),

			'>' => Out.push_str(Entity::Greater_Than),

			'"' => Out.push_str(Entity::Quote),

			Each => Out.push(Each),
		}
	}

	Out
}
