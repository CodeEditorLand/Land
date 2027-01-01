//! # Hosted::Escape::HTML::Entity: canonical HTML entity spellings
//!
//! ## Contract
//!
//! - `Ampersand`, `Less_Than`, `Greater_Than`, `Quote` and `Apostrophe` are the
//!   one spellings for the five HTML characters this crate escapes.
//! - `Fn(<Character>) -> Option<&'static str>`: returns the entity for one of
//!   those five characters and `None` for every other character.
//!
//! ## Limits
//!
//! - Named/numeric character references beyond these five are not decoded or
//!   emitted here.

/// `&` as an HTML entity.
pub const Ampersand: &str = "&amp;";

/// `<` as an HTML entity.
pub const Less_Than: &str = "&lt;";

/// `>` as an HTML entity.
pub const Greater_Than: &str = "&gt;";

/// `"` as an HTML entity.
pub const Quote: &str = "&quot;";

/// `'` as an HTML numeric entity.
pub const Apostrophe: &str = "&#39;";

/// The HTML entity for one character, or `None` when it needs no escaping.
pub fn Fn(Character: char) -> Option<&'static str> {
	match Character {
		'&' => Some(Ampersand),

		'<' => Some(Less_Than),

		'>' => Some(Greater_Than),

		'"' => Some(Quote),

		'\'' => Some(Apostrophe),

		_ => None,
	}
}
