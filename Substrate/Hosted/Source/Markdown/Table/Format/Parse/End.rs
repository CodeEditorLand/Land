//! # Hosted::Markdown::Table::Format::Parse::End: end of a tag opening
//!
//! ## Contract
//!
//! - `Fn(<Source>, <At>) -> Option<usize>`: the index of the `>` that ends the
//!   tag opening at `At`.
//!
//! ## Limits
//!
//! - Tracks quotes only; no nesting.

/// The index of the `>` that ends the tag opening at `At`.
///
/// Quotes are tracked because a `>` inside an attribute value is legal
/// markup and is not the end of the tag.
pub(in crate::Markdown::Table::Format) fn Fn(
	Source: &str,

	At: usize,
) -> Option<usize> {
	let Bytes = Source.as_bytes();

	let mut At = At;

	let mut Quote = 0u8;

	while At < Bytes.len() {
		let Each = Bytes[At];

		if Quote == 0 {
			if Each == super::super::Text::Double::Const
				|| Each == super::super::Text::Single::Const
			{
				Quote = Each;
			} else if Each == b'>' {
				return Some(At);
			}
		} else if Each == Quote {
			Quote = 0;
		}

		At += 1;
	}

	None
}
