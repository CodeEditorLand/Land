//! # Hosted::Text::Starts_Ignore_ASCII_Case: case-insensitive ASCII prefix
//!
//! ## Contract
//!
//! - `Fn(<Text>, <Prefix>) -> bool`: whether `<Text>` starts with `<Prefix>`
//!   when ASCII letters are compared without case.
//!
//! ## Limits
//!
//! - ASCII folding only and no allocation; compares bytes, so a non-ASCII
//!   prefix matches only an identical byte sequence.

/// Whether `Text` starts with `Prefix`, ignoring ASCII case.
pub fn Fn(Text: &str, Prefix: &str) -> bool {
	Text.len() >= Prefix.len()
		&& Text.as_bytes()[..Prefix.len()]
			.eq_ignore_ascii_case(Prefix.as_bytes())
}
