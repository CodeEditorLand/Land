//! # Style::Keys::Sort::Rewrite_Range: rewrite one source range
//!
//! ## Contract
//!
//! - `Fn(Source, Start, End, All) -> String` MUST rewrite one range of the
//!   source, handling containers at this level through `Rewrite_Container::Fn`,
//!   including the last entry's trailing comment and trailing comma in the
//!   rewritten extent.
//!
//! ## Limits
//!
//! - Falls back to the unchanged range on a splice failure.

/// Rewrite one range of the source, handling containers at this level.
pub fn Fn(
	Source: &str,

	Start: usize,

	End: usize,

	All: &[Object_Literal::KeysObject_Literal],
) -> String {
	let Range = Source.get(Start..End).unwrap_or("");

	let mut Cursor = Start;

	let mut Edits: Vec<(usize, usize, String)> = Vec::new();

	for Each in All {
		let First = Each.Entries[0].Start;

		let Last_Entry = &Each.Entries[Each.Entries.len() - 1];

		let Last = match Last_Entry.Comment {
			Some((_, Finish)) => Finish,

			None => {
				let mut At = Last_Entry.End;

				while Source
					.as_bytes()
					.get(At)
					.is_some_and(|Byte| *Byte == b' ' || *Byte == b'\t')
				{
					At += 1;
				}

				match Source.as_bytes().get(At) == Some(&b',') {
					true => At + 1,

					false => Last_Entry.End,
				}
			},
		};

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

use super::super::Object_Literal;
