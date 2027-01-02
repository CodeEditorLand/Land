//! # Reactor::Codec::Shape::Parse::Strip_Comments: one parser leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Parse::Strip_Comments` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Reactor::Codec::Shape::Parse` router; parser behavior is unchanged.

/// Replace comments with spaces, preserving newlines and quoted strings.
pub(super) fn Fn(Text: &str) -> String {
	let mut Out = String::with_capacity(Text.len());

	let mut Chars = Text.chars().peekable();

	while let Some(Character) = Chars.next() {
		if Character == '"' || Character == '\'' || Character == '`' {
			Out.push(Character);

			let mut Escaped = false;

			for Next in Chars.by_ref() {
				Out.push(Next);

				if Escaped {
					Escaped = false;

					continue;
				}

				if Next == '\\' {
					Escaped = true;

					continue;
				}

				if Next == Character {
					break;
				}
			}

			continue;
		}

		if Character == '/' {
			match Chars.peek().copied() {
				Some('/') => {
					Chars.next();

					Out.push(' ');

					Out.push(' ');

					while let Some(Next) = Chars.next() {
						if Next == '\n' {
							Out.push('\n');

							break;
						}

						Out.push(' ');
					}

					continue;
				},

				Some('*') => {
					Chars.next();

					Out.push(' ');

					Out.push(' ');

					let mut Prev = '\0';

					while let Some(Next) = Chars.next() {
						if Next == '\n' {
							Out.push('\n');
						} else {
							Out.push(' ');
						}

						if Prev == '*' && Next == '/' {
							break;
						}

						Prev = Next;
					}

					continue;
				},

				_ => {},
			}
		}

		Out.push(Character);
	}

	Out
}
