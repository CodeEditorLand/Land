//! # Eliminate::Stage::TypeScript::Edit::LineRange: the byte range to delete for a statement

/// The byte range to delete for a statement: the whole line when only
/// whitespace surrounds it, otherwise the statement alone.
pub(in crate::Stage::TypeScript) fn Fn(
	Source:&str,

	Span:Span,
) -> (usize, usize) {

	let Bytes = Source.as_bytes();

	let Start = Span.start as usize;

	let End = Span.end as usize;

	let mut LineStart = Start;

	while LineStart > 0 && Bytes[LineStart - 1] != b'\n' {
		LineStart -= 1;
	}

	let mut LineEnd = End;

	while LineEnd < Bytes.len() && Bytes[LineEnd] != b'\n' {
		LineEnd += 1;
	}

	let Alone = Source.get(LineStart..Start).unwrap_or("").trim().is_empty()

		&& Source.get(End..LineEnd).unwrap_or("").trim().is_empty();

	match Alone {
		true => {
			let mut After = match LineEnd < Bytes.len() {
				true => LineEnd + 1,

				false => LineEnd,
			};

			// Swallow one following blank line so the deletion leaves no gap.
			let mut Next = After;

			while Next < Bytes.len()

				&& (Bytes[Next] == b' ' || Bytes[Next] == b'\t')

			{
				Next += 1;
			}

			match Next < Bytes.len() && Bytes[Next] == b'\n' {
				true => After = Next + 1,

				false => {},
			}

			(LineStart, After)
		},

		false => (Start, End),
	}
}

use Syntactic::TypeScript::Oxc::Span;
