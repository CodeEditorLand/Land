//! # Reactor::Codec::Shape::Parse::Parse_String_Literal: one parser leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Parse::Parse_String_Literal` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Reactor::Codec::Shape::Parse` router; parser behavior is unchanged.

/// Parse a quoted string literal; returns the unescaped value and the byte
/// offset just after the closing quote.
pub(super) fn Fn(S: &str) -> Option<(String, usize)> {
	let Quote = S.chars().next()?;

	if Quote != '"' && Quote != '\'' && Quote != '`' {
		return None;
	}

	let mut Value = String::new();

	let mut Index = Quote.len_utf8();

	while Index < S.len() {
		let Character = S[Index..].chars().next()?;

		if Character == '\\' {
			Index += 1;

			if Index >= S.len() {
				return None;
			}

			let Escaped = S[Index..].chars().next()?;

			Index += Escaped.len_utf8();

			match Escaped {
				'n' => Value.push('\n'),

				'r' => Value.push('\r'),

				't' => Value.push('\t'),

				'0' => Value.push('\0'),

				'b' => Value.push('\u{0008}'),

				'f' => Value.push('\u{000C}'),

				'v' => Value.push('\u{000B}'),

				'\\' => Value.push('\\'),

				'\'' => Value.push('\''),

				'"' => Value.push('"'),

				'`' => Value.push('`'),

				'x' => {
					let (Code, Next) = Decode_Hex(S, Index, 2)?;

					Index = Next;

					Value.push(char::from_u32(Code)?);
				},

				'u' => {
					if S[Index..].starts_with('{') {
						let Close = S[Index + 1..].find('}')? + Index + 1;

						let Digits = &S[Index + 1..Close];

						if Digits.is_empty() || Digits.len() > 6 {
							return None;
						}

						let (Code, _) = Decode_Hex(Digits, 0, Digits.len())?;

						Value.push(char::from_u32(Code)?);

						Index = Close + 1;
					} else {
						let (First, After_First) = Decode_Hex(S, Index, 4)?;

						Index = After_First;

						if (0xD800..=0xDBFF).contains(&First) {
							if !S[Index..].starts_with("\\u") {
								return None;
							}

							let (Second, After_Second) =
								Decode_Hex(S, Index + 2, 4)?;

							if !(0xDC00..=0xDFFF).contains(&Second) {
								return None;
							}

							Index = After_Second;

							Value.push(char::from_u32(
								0x10000
									+ ((First - 0xD800) << 10)
									+ (Second - 0xDC00),
							)?);
						} else {
							Value.push(char::from_u32(First)?);
						}
					}
				},

				Other => Value.push(Other),
			}

			continue;
		}

		Index += Character.len_utf8();

		if Character == Quote {
			return Some((Value, Index));
		}

		Value.push(Character);
	}

	None
}


use super::Decode_Hex::Fn as Decode_Hex;
