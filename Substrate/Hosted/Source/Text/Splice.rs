//! # Hosted::Text::Splice: apply sorted byte edits to source text
//!
//! ## Contract
//!
//! - `Fn(<Source>, <Edits>) -> Result<String, String>`: applies sorted `(start,
//!   end, replacement)` byte edits, refusing overlap or an out-of-range span.
//! - Refuses overlap, a reversed span, an out-of-range span or a non-char
//!   boundary as `Err("overlapping or out-of-range edit")` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Expects edits sorted by start; callers sort before calling.
//! - Does not merge adjacent or equal edits; equal spans are refused.

/// Applies sorted byte edits, refusing overlap or an out-of-range span.
pub fn Fn(
	Source:&str,

	Edits:&[(usize, usize, String)],
) -> Result<String, String> {

	let mut Last = 0usize;

	let mut Last_Empty = false;

	for (Start, End, _) in Edits {
		match *Start < Last
			|| *End < *Start
			|| *End > Source.len()

			|| (*Start == *End && *Start == Last && Last_Empty)

			|| !Source.is_char_boundary(*Start)

			|| !Source.is_char_boundary(*End)

		{
			true => return Err("overlapping or out-of-range edit".to_string()),

			false => {},
		}

		Last = *End;

		Last_Empty = *Start == *End;
	}

	let mut Out = super::Builder::TextBuilderRow::New();

	let mut Cursor = 0usize;

	for (Start, End, Replacement) in Edits {
		Out.Text(Source.get(Cursor..*Start).unwrap_or(""));

		Out.Text(Replacement);

		Cursor = *End;
	}

	Out.Text(Source.get(Cursor..).unwrap_or(""));

	Ok(Out.Finish())
}
