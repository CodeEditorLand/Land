//! # Style::Keys::Sort::Attach_Comments: extend entries over their comments
//!
//! ## Contract
//!
//! - `Fn(Source, Comments, Entries)` MUST extend each entry's `Start` over the
//!   comment-only lines directly above it (leading) and record a same-line
//!   comment after it (trailing) without consuming the comma before it, so
//!   comments travel with the key and separators stay in their slots.
//!
//! ## Limits
//!
//! - Only comments separated by whitespace and at most one newline.

/// Extend each entry over the comments the parser attached to it: the
/// comment-only lines directly above it (leading) and a same-line comment
/// after it (trailing), so comments travel with the key they document.
pub fn Fn(
	Source: &str,

	Comments: &[(usize, usize)],

	Entries: &mut [Entry::KeysEntryRow],
) {
	let Count = Entries.len();

	for Index in 0..Count {
		let Floor = match Index {
			0 => 0,

			_ => Entries[Index - 1].End,
		};

		let mut Start = Entries[Index].Start;

		loop {
			let mut Found: Option<usize> = None;

			for (Begin, End) in Comments {
				match *End > Start || *Begin < Floor {
					true => continue,

					false => {},
				}

				let Gap = Source.get(*End..Start).unwrap_or("");

				match (Gap.chars().all(|Each| Each.is_whitespace())
					&& Gap.matches('\n').count() <= 1)
					&& super::super::Rule::Own_Line::Fn(Source, *Begin)
				{
					true => Found = Some(*Begin),

					false => {},
				}
			}

			match Found {
				Some(New) => Start = New,

				None => break,
			}
		}

		Entries[Index].Start = Start;

		let End = Entries[Index].End;

		for (Begin, Finish) in Comments {
			match *Begin < End {
				true => continue,

				false => {},
			}

			match Source
				.get(End..*Begin)
				.unwrap_or("")
				.chars()
				.all(|Each| Each == ',' || Each == ' ' || Each == '\t')
			{
				true => {
					Entries[Index].Comment = Some((*Begin, *Finish));

					break;
				},

				false => {},
			}
		}
	}
}

use super::super::Entry;
