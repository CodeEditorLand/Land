//! # Reactor::Codec::Shape::Parse::Split_Members: one parser leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Parse::Split_Members` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Reactor::Codec::Shape::Parse` router; parser behavior is unchanged.

/// Split object members at top-level `;`, `,` or newline; a newline that
/// continues a union/intersection or arrow is not a separator.
pub(super) fn Fn(Text: &str) -> Vec<&str> {
	let mut Parts: Vec<&str> = Vec::new();

	let mut Start = 0usize;

	let mut Angle = 0usize;

	let mut Paren = 0usize;

	let mut Brace = 0usize;

	let mut Bracket = 0usize;

	let mut Quote: Option<char> = None;

	let mut Escape = false;

	for (Index, Character) in Text.char_indices() {
		if let Some(Open_Quote) = Quote {
			if Escape {
				Escape = false;
			} else if Character == '\\' {
				Escape = true;
			} else if Character == Open_Quote {
				Quote = None;
			}

			continue;
		}

		match Character {
			'"' | '\'' | '`' => Quote = Some(Character),

			'<' => Angle += 1,

			'>' => {
				if !(Text[..Index].trim_end().chars().next_back() == Some('='))
				{
					Angle = Angle.saturating_sub(1);
				}
			},

			'(' => Paren += 1,

			')' => Paren = Paren.saturating_sub(1),

			'{' => Brace += 1,

			'}' => Brace = Brace.saturating_sub(1),

			'[' => Bracket += 1,

			']' => Bracket = Bracket.saturating_sub(1),

			';' | ','
				if Angle == 0 && Paren == 0 && Brace == 0 && Bracket == 0 =>
			{
				Parts.push(&Text[Start..Index]);

				Start = Index + 1;
			},

			'\n' | '\r'
				if Angle == 0 && Paren == 0 && Brace == 0 && Bracket == 0 =>
			{
				let Continuation = matches!(
					Text[..Index].trim_end().chars().next_back(),
					Some('|' | '&' | ':' | '=' | '>')
				) || matches!(
					Text[Index + Character.len_utf8()..]
						.trim_start()
						.chars()
						.next(),
					Some('|' | '&')
				);

				if !Continuation {
					Parts.push(&Text[Start..Index]);

					Start = Index + Character.len_utf8();
				}
			},

			_ => {},
		}
	}

	Parts.push(&Text[Start..]);

	Parts
}
