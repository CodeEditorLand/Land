//! # Eliminate::Transform::Span: a span or token list as byte offsets
//!
//! ## Contract
//!
//! - `Fn(Each:Span, Source:&str) -> Option<(usize, usize)>`: the byte range a
//!   `proc_macro2` span covers in `Source`, or `None` when it has no location.
//! - `Tokens<T:ToTokens>(Node:&T, Source:&str) -> Option<(usize, usize)>`: the
//!   byte range covering a node's first through last token.
//! - `Delete(Start:usize, End:usize, Source:&str) -> (usize, usize)`: the range
//!   to delete for a statement: the whole line when only whitespace surrounds
//!   it, otherwise the statement and the spaces that follow it.
//! - `MUST` convert one-based lines and zero-based character columns to byte
//!   offsets one character at a time (mechanism: `LineColToByte`).
//! - Refuses a span whose start and end are both zero, a line below one and a
//!   column past the end of the line (mechanism: `Option`).
//!
//! ## Limits
//!
//! - Relies on `proc_macro2`'s line/column data; a synthetic span has no
//!   location.
//! - Does not validate the range against the token it came from; the caller
//!   checks the bytes with `Edit::Fn`.

use proc_macro2::Span as Macro_Span;

use quote::ToTokens;

/// The byte range a span covers in the source, when it carries one.
pub fn Fn(Each:Macro_Span, Source:&str) -> Option<(usize, usize)> {

	let Start = Each.start();

	let End = Each.end();

	let StartByte = LineColToByte(Source, Start.line, Start.column)?;

	let EndByte = LineColToByte(Source, End.line, End.column)?;

	match StartByte == 0 && EndByte == 0 {
		true => None,

		false => Some((StartByte, EndByte)),
	}
}

/// The byte range covering a node's first through last token.
pub fn Tokens<T:ToTokens>(Node:&T, Source:&str) -> Option<(usize, usize)> {

	let mut Stream = proc_macro2::TokenStream::new();

	Node.to_tokens(&mut Stream);

	let Trees:Vec<_> = Stream.into_iter().collect();

	let First = Trees.first()?.span();

	let Last = Trees.last()?.span();

	let Joined = First.join(Last)?;

	Fn(Joined, Source)
}

/// The byte range to delete for a statement spanning `Start..End`: the whole
/// line when only whitespace surrounds it, otherwise the statement and any
/// spaces that follow it.
pub fn Delete(Start:usize, End:usize, Source:&str) -> (usize, usize) {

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

	let Alone = Prefix.trim().is_empty() && Suffix.trim().is_empty();

	match Alone {
		true => {
			let After = match LineEnd < Bytes.len() && Bytes[LineEnd] == b'\n' {
				true => LineEnd + 1,

				false => LineEnd,
			};

			(LineStart, After)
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

/// Convert a one-based line and a zero-based character column to a byte
/// offset.
fn LineColToByte(Source:&str, Line:usize, Col:usize) -> Option<usize> {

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
