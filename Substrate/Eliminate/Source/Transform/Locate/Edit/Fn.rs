//! # Eliminate::Transform::Locate::Edit::Fn: apply the edits in one pass

/// Apply the edits in one pass, or refuse the whole set.
pub fn Fn(Source: &str, Edits: &[LocateEdit]) -> Option<String> {
	let mut Sorted = Edits.to_vec();

	Sorted.sort_by_key(|Each| Each.Start);

	let Bytes = Source.as_bytes();

	let mut Result = String::with_capacity(Source.len());

	let mut Cursor = 0usize;

	let mut LastStart: Option<usize> = None;

	for Each in &Sorted {
		match Each.Start > Each.End || Each.End > Bytes.len() {
			true => return None,

			false => {},
		}

		match Source.is_char_boundary(Each.Start)
			&& Source.is_char_boundary(Each.End)
		{
			true => {},

			false => return None,
		}

		match Each.Start < Cursor || LastStart == Some(Each.Start) {
			true => return None,

			false => {},
		}

		LastStart = Some(Each.Start);

		match Source.get(Each.Start..Each.End) {
			Some(Found) if Found == Each.Expected.as_str() => {},

			_ => return None,
		}

		Result.push_str(&Source[Cursor..Each.Start]);

		Result.push_str(&Each.Replacement);

		Cursor = Each.End;
	}

	Result.push_str(&Source[Cursor..]);

	Some(Result)
}

use super::LocateEdit;
