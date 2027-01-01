//! # Eliminate::Transform::Locate::Span::LineColToByte: line and column to bytes

/// Convert a one-based line and a zero-based character column to a byte
/// offset.
pub(super) fn Fn(Source: &str, Line: usize, Col: usize) -> Option<usize> {
	match Line {
		0 => return None,

		_ => {},
	}

	let mut CurrentLine = 1usize;

	let mut LineStart = 0usize;

	for (ByteIdx, Character) in Source.char_indices() {
		match CurrentLine == Line {
			true => {
				LineStart = ByteIdx;

				break;
			},

			false => {},
		}

		match Character == '\n' {
			true => CurrentLine += 1,

			false => {},
		}
	}

	match CurrentLine == Line {
		true => {},

		false => return None,
	}

	// Walk Col characters forward from the start of the line.
	let mut ByteOffset = LineStart;

	for _ in 0..Col {
		match ByteOffset >= Source.len() {
			true => return None,

			false => {},
		}

		let Character = Source[ByteOffset..].chars().next()?;

		match Character == '\n' {
			true => return None,

			false => {},
		}

		ByteOffset += Character.len_utf8();
	}

	Some(ByteOffset)
}
