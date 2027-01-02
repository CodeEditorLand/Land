//! # Reactor::Codec::Shape::Parse::Top_Level_Positions: one parser leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Parse::Top_Level_Positions` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Reactor::Codec::Shape::Parse` router; parser behavior is unchanged.

/// Byte indices of characters outside quotes and at zero bracket depth.
pub(super) fn Fn(Text: &str) -> Vec<usize> {
	let mut Positions: Vec<usize> = Vec::new();

	let mut Angle = 0usize;

	let mut Paren = 0usize;

	let mut Brace = 0usize;

	let mut Bracket = 0usize;

	let mut Quote: Option<char> = None;

	let mut Escape = false;

	let Zero = |Angle: usize, Paren: usize, Brace: usize, Bracket: usize| {
		Angle == 0 && Paren == 0 && Brace == 0 && Bracket == 0
	};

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
			'"' | '\'' | '`' => {
				if Zero(Angle, Paren, Brace, Bracket) {
					Positions.push(Index);
				}

				Quote = Some(Character);
			},

			'<' => {
				if Zero(Angle, Paren, Brace, Bracket) {
					Positions.push(Index);
				}

				Angle += 1;
			},

			'>' => {
				let Arrow =
					Text[..Index].trim_end().chars().next_back() == Some('=');

				if Arrow {
					if Zero(Angle, Paren, Brace, Bracket) {
						Positions.push(Index);
					}
				} else {
					Angle = Angle.saturating_sub(1);
				}
			},

			'(' => {
				if Zero(Angle, Paren, Brace, Bracket) {
					Positions.push(Index);
				}

				Paren += 1;
			},

			')' => Paren = Paren.saturating_sub(1),

			'{' => {
				if Zero(Angle, Paren, Brace, Bracket) {
					Positions.push(Index);
				}

				Brace += 1;
			},

			'}' => Brace = Brace.saturating_sub(1),

			'[' => {
				if Zero(Angle, Paren, Brace, Bracket) {
					Positions.push(Index);
				}

				Bracket += 1;
			},

			']' => Bracket = Bracket.saturating_sub(1),

			_ => {
				if Zero(Angle, Paren, Brace, Bracket) {
					Positions.push(Index);
				}
			},
		}
	}

	Positions
}
