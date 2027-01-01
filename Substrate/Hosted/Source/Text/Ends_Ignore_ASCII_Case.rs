//! # Hosted::Text::Ends_Ignore_ASCII_Case: case-insensitive ASCII suffix
//!
//! ## Contract
//!
//! - `Fn(<Text>, <Suffix>) -> bool`: whether `<Text>` ends with `<Suffix>` when
//!   ASCII letters are compared without case.
//!
//! ## Limits
//!
//! - ASCII folding only and no allocation; compares bytes, so a non-ASCII
//!   suffix matches only an identical byte sequence.

/// Whether `Text` ends with `Suffix`, ignoring ASCII case.
pub fn Fn(Text: &str, Suffix: &str) -> bool {
	Text.len() >= Suffix.len()
		&& Text.as_bytes()[Text.len() - Suffix.len()..]
			.eq_ignore_ascii_case(Suffix.as_bytes())
}
