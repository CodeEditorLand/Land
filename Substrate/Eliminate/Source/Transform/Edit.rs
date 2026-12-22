//! # Eliminate::Transform::Edit: validated byte-range edits
//!
//! ## Contract
//!
//! - `Struct`: one edit: the byte span `Start..End`, the `Expected` bytes the
//!   span must hold, and the `Replacement` bytes.
//! - `Fn(Source:&str, Edits:&[Struct]) -> Option<String>`: apply the edits,
//!   sorted by `Start`, in one pass, or return `None` for the whole set.
//! - `MUST NOT` re-read a replacement as source; the result is built from the
//!   source slices between edits (mechanism: `Cursor` into `Source`).
//! - Refuses a reversed or out-of-range span, a span that splits a UTF-8 code
//!   point, an overlapping range and bytes that differ from `Expected`
//!   (mechanism: `Option`, `match`).
//!
//! ## Limits
//!
//! - Does not report which edit was refused; the answer is one `None`.
//! - Does not merge edits that start at the same offset; the second one is
//!   refused as overlapping.
//! - Does not validate the result as Rust; callers re-parse it.

/// One validated range edit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// The first byte of the span.
	pub Start:usize,

	/// The byte after the span.
	pub End:usize,

	/// The bytes the span must hold before the edit applies.
	pub Expected:String,

	/// The bytes that replace the span.
	pub Replacement:String,
}

/// Apply the edits in one pass, or refuse the whole set.
pub fn Fn(Source:&str, Edits:&[Struct]) -> Option<String> {

	let mut Sorted = Edits.to_vec();

	Sorted.sort_by_key(|Each| Each.Start);

	let Bytes = Source.as_bytes();

	let mut Result = String::with_capacity(Source.len());

	let mut Cursor = 0usize;

	let mut LastStart:Option<usize> = None;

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
