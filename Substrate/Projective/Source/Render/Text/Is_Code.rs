//! # Projective::Render::Text::Is_Code: whether a cell is code-like
//!
//! ## Contract
//!
//! - `Fn(Text) -> bool` MUST report whether one flat cell is code-like from its
//!   text alone: an identifier, path, expression or scalar with no whitespace,
//!   and not a bare number or dash.
//!
//! ## Limits
//!
//! - A JSON array or object is code by its type (`Cell::Enum::Code`), never by
//!   parsing its rendered text.

/// Whether one flat cell is code-like from its text alone: an identifier,
/// path, expression or scalar with no whitespace, and not a bare number or
/// dash. A JSON array or object is code by its type (`Cell::Code`), never by
/// parsing its rendered text.
pub(in crate::Render) fn Fn(Text:&str) -> bool {

	!Text.chars().any(char::is_whitespace)

		&& !Text
			.chars()
			.all(|Each| Each.is_ascii_digit() || Each == '.' || Each == '-')
}
