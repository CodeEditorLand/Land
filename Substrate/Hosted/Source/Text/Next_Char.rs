//! # Hosted::Text::Next_Char: checked UTF-8 character advance
//!
//! ## Contract
//!
//! - `Fn(<Text>, <At>) -> Option<(char, usize)>`: returns the character
//!   starting at byte offset `<At>` and its UTF-8 width, or `None` when `<At>`
//!   is past the end or not on a character boundary.
//! - `MUST NOT` panic or allocate (mechanism: `str::get`).
//!
//! ## Limits
//!
//! - Returns one character per call; manual scanners advance by the returned
//!   width.

/// Returns the character starting at `At` and its UTF-8 width, or `None` when
/// `At` is out of bounds or not a character boundary.
pub fn Fn(Text: &str, At: usize) -> Option<(char, usize)> {
	let Character = Text.get(At..)?.chars().next()?;

	Some((Character, Character.len_utf8()))
}
