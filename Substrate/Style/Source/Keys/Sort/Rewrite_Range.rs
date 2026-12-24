//! # Style::Keys::Sort::Rewrite_Range: rewrite one source range
//!
//! ## Contract
//!
//! - `Fn(Source, Start, End, All) -> String` MUST rewrite one range of the
//!   source, handling containers at this level through
//!   `Rewrite_Container::Fn`.
//!
//! ## Limits
//!
//! - Falls back to the unchanged range on a splice failure.

use super::super::Container;

/// Rewrite one range of the source, handling containers at this level.
pub fn Fn(
	Source:&str,

	Start:usize,

	End:usize,

	All:&[Container::Struct],
) -> String {
	let Range = Source.get(Start..End).unwrap_or("");

	let mut Cursor = Start;

	let mut Edits:Vec<(usize, usize, String)> = Vec::new();

	for Each in All {
		let First = Each.Entries[0].Start;

		let Last = Each.Entries[Each.Entries.len() - 1].End;

		match First < Start || Last > End || First < Cursor {
			true => continue,

			false => {},
		}

		Edits.push((
			First - Start,
			Last - Start,
			super::Rewrite_Container::Fn(Source, Each, All),
		));

		Cursor = Last;
	}

	Hosted::Text::Splice::Fn(Range, &Edits)
		.unwrap_or_else(|_| Range.to_string())
}
