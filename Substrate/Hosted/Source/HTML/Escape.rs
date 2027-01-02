//! # Hosted::HTML::Escaping::Escape: escape prose text for HTML
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: `<` becomes `&lt;`; an `&` that starts an entity
//!   reference (`&#<digits>;` or `&<alphanumeric>;`) becomes `&amp;`, otherwise
//!   it stays `&`.
//!
//! ## Limits
//!
//! - Covers only what Markdown prose needs: `<` and entity-leading `&`; other
//!   HTML syntax is left to the caller.

/// Escapes `<` and entity-leading `&` in prose text.
pub fn Fn(Text: &str) -> String {
	let Chars: Vec<char> = Text.chars().collect();

	let mut Parts: Vec<String> = Vec::new();

	let mut At = 0usize;

	while At < Chars.len() {
		match Chars[At] {
			'&' => {
				if super::EntityAt::Fn(&Chars, At + 1) {
					Parts.push(String::from(
						crate::Escape::HTML::Entity::Ampersand,
					));
				} else {
					Parts.push(String::from("&"));
				}

				At += 1;
			},

			'<' => {
				Parts
					.push(String::from(crate::Escape::HTML::Entity::Less_Than));

				At += 1;
			},

			Other => {
				Parts.push(Other.to_string());

				At += 1;
			},
		}
	}

	Parts.concat()
}
