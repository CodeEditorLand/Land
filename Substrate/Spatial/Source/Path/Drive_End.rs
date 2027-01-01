//! # Spatial::Path::Drive_End: locate a URI drive root
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> Option<usize>` MUST return `Some(3)` when `<Text>` starts
//!   with `/`, an ASCII letter and `:` (the URI form `/C:`), and `None`
//!   otherwise.
//!
//! ## Limits
//!
//! - Recognises the leading root only; does not require a following `/` or the
//!   end of the text. Borrows nothing and allocates nothing.

/// The byte length of a leading URI drive root (`/C:`) when present.
pub fn Fn(Text:&str) -> Option<usize> {

	let Bytes = Text.as_bytes();

	if Bytes.len() >= 3
		&& Bytes[0] == b'/'
		&& Bytes[1].is_ascii_alphabetic()

		&& Bytes[2] == b':'
	{
		Some(3)
	} else {
		None
	}
}
