//! # Eliminate::Transform::Locate::Span::Delete: the range to delete for a statement

/// The byte range to delete for a statement spanning `Start..End`: the whole
/// line when only whitespace surrounds it, otherwise the statement and any
/// spaces that follow it.
pub fn Fn(Start: usize, End: usize, Source: &str) -> (usize, usize) {
	let Bytes = Source.as_bytes();

	let mut LineStart = Start;

	while LineStart > 0 && Bytes[LineStart - 1] != b'\n' {
		LineStart -= 1;
	}

	let Prefix = Source.get(LineStart..Start).unwrap_or("");

	let mut LineEnd = End;

	while LineEnd < Bytes.len() && Bytes[LineEnd] != b'\n' {
		LineEnd += 1;
	}

	let Suffix = Source.get(End..LineEnd).unwrap_or("");

	match Prefix.trim().is_empty() && Suffix.trim().is_empty() {
		true => {
			(
				LineStart,
				match LineEnd < Bytes.len() && Bytes[LineEnd] == b'\n' {
					true => LineEnd + 1,

					false => LineEnd,
				},
			)
		},

		false => {
			let mut Trimmed = End;

			while Trimmed < Bytes.len() {
				match Bytes[Trimmed] {
					b' ' | b'\t' => Trimmed += 1,

					_ => break,
				}
			}

			(Start, Trimmed)
		},
	}
}
