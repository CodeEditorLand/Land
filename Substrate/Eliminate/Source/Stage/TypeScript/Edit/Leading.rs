//! # Eliminate::Stage::TypeScript::Edit::Leading: the comment block above a declaration
//!
//! Shared owner for the leading-comment byte range used by both the
//! TypeScript stage and `Transform::Apply::PreservePass`.

/// The byte range of the contiguous comment lines directly above `Start`,
/// when the line directly above is a comment; `None` otherwise.
pub(crate) fn Fn(Source:&str, Start:usize) -> Option<(usize, usize)> {

	let Head = Source.get(..Start)?;

	let LineStart = Head.rfind('\n').map(|Index| Index + 1).unwrap_or(0);

	let mut BlockStart = LineStart;

	let mut Cursor = LineStart;

	let mut Found = false;

	while Cursor > 0 {
		let PrevEnd = Cursor - 1;

		let PrevStart = Head
			.get(..PrevEnd)?
			.rfind('\n')
			.map(|Index| Index + 1)
			.unwrap_or(0);

		let Line = Source.get(PrevStart..PrevEnd)?;

		let Trimmed = Line.trim();

		match Trimmed.is_empty() {
			true => break,

			false => {},
		}

		match Trimmed.starts_with("//")

			|| Trimmed.starts_with("/*")

			|| Trimmed.starts_with('*')

			|| Trimmed.ends_with("*/")

		{
			true => {
				Found = true;

				BlockStart = PrevStart;

				Cursor = PrevStart;
			},

			false => break,
		}
	}

	match Found {
		true => Some((BlockStart, LineStart)),

		false => None,
	}
}
