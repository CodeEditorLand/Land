//! # Syntactic::Text::Patch::Fn: apply the edits to one source text, or refuse all of them

/// Apply the edits to one source text, or refuse all of them.
///
/// # Errors
///
/// Returns `Refusal` when a span is out of range, split, overlapping,
/// ambiguous, drifted from `Expected`, or the realised length overflows.
pub fn Fn(Source:&str, Edits:&[Edit]) -> Result<String, Refusal> {

	let mut Sorted:Vec<&Edit> = Edits.iter().collect();

	Sorted.sort_by_key(|Each| (Each.Start, Each.End));

	// The output length is the source length plus each edit's delta. Compute it
	// before allocating: an expanding transformation must not reallocate, and a
	// sum that overflows must be refused rather than wrapped.
	let mut Length:usize = Source.len();

	for Each in &Sorted {
		match Each.End > Source.len() {
			true => {
				return Err(Refusal::Range);
			},

			false => {},
		}

		let Original = match Each.End.checked_sub(Each.Start) {
			Some(Each) => Each,

			None => {
				return Err(Refusal::Range);
			},
		};

		Length = match Length
			.checked_sub(Original)
			.and_then(|Remaining| Remaining.checked_add(Each.Replacement.len()))

		{
			Some(Each) => Each,

			None => {
				return Err(Refusal::Capacity);
			},
		};
	}

	let mut Cursor = 0;

	let mut Previous:Option<&Edit> = None;

	let mut Result = String::with_capacity(Length);

	for Each in Sorted {
		match Each.Start > Each.End || Each.End > Source.len() {
			true => {
				return Err(Refusal::Range);
			},

			false => {},
		}

		match Source.is_char_boundary(Each.Start)

			&& Source.is_char_boundary(Each.End)

		{
			true => {},

			false => {
				return Err(Refusal::Boundary);
			},
		}

		match Each.Start < Cursor {
			true => {
				return Err(Refusal::Overlap);
			},

			false => {},
		}

		match Previous {
			Some(Before) => {
				match (Before.End == Each.Start)

					&& (Before.Start == Before.End || Each.Start == Each.End)

				{
					true => {
						return Err(Refusal::AmbiguousInsertion);
					},

					false => {},
				}
			},

			None => {},
		}

		match &Source[Each.Start..Each.End] == Each.Expected.as_str() {
			true => {},

			false => {
				return Err(Refusal::Drift);
			},
		}

		Result.push_str(&Source[Cursor..Each.Start]);

		Result.push_str(&Each.Replacement);

		Cursor = Each.End;

		Previous = Some(Each);
	}

	Result.push_str(&Source[Cursor..]);

	Ok(Result)
}

use super::{Edit::PatchEdit as Edit, Refusal::PatchRefusal as Refusal};
