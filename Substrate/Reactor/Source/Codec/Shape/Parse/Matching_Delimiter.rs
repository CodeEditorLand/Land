//! # Reactor::Codec::Shape::Parse::Matching_Delimiter: one parser leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Parse::Matching_Delimiter` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Reactor::Codec::Shape::Parse` router; parser behavior is unchanged.

/// Find the delimiter matching the opener at `Open_Index`.
pub(super) fn Fn(
	Text: &str,

	Open_Index: usize,

	Open: char,

	Close: char,
) -> Option<usize> {
	let mut Depth = 0usize;

	let mut Quote: Option<char> = None;

	let mut Escape = false;

	for (Offset, Character) in Text[Open_Index..].char_indices() {
		let Index = Open_Index + Offset;

		if let Some(Open_Quote) = Quote {
			if Escape {
				Escape = false;
			} else if Character == '\\' {
				Escape = true;
			} else if Character == Open_Quote {
				Quote = None;
			}

			continue;
		}

		if Character == '"' || Character == '\'' || Character == '`' {
			Quote = Some(Character);

			continue;
		}

		if Character == Open {
			Depth += 1;

			continue;
		}

		if Character == Close {
			// The `>` of an arrow `=>` closes no angle bracket.
			if Close == '>'
				&& Text[..Index].trim_end().chars().next_back() == Some('=')
			{
				continue;
			}

			Depth = Depth.saturating_sub(1);

			if Depth == 0 {
				return Some(Index);
			}
		}
	}

	None
}
