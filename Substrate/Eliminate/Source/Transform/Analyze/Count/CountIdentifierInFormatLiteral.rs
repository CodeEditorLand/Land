//! # Eliminate::Transform::Analyze::Count::CountIdentifierInFormatLiteral: implicit format captures

/// Count the implicit `{Target}` captures inside one format literal.
///
/// Braces are scanned left to right so `{{` escapes consume both characters:
/// `{{{{{Key}}}}}` is two literal braces followed by a real `{Key}` capture,
/// even though the capture's opening brace is immediately preceded by `{`.
pub(crate) fn Fn(Literal:&str, Target:&str) -> usize {

	let Chars:Vec<char> = Literal.chars().collect();

	let mut Count = 0usize;

	let mut Position = 0usize;

	while Position < Chars.len() {
		match Chars[Position] {
			'{' => {
				match Chars.get(Position + 1) {
					Some('{') => {
						Position += 2;

						continue;
					},

					_ => {},
				}

				let mut End = Position + 1;

				let mut Name = String::new();

				while End < Chars.len()

					&& (Chars[End].is_alphanumeric() || Chars[End] == '_')

				{
					Name.push(Chars[End]);

					End += 1;
				}

				match Name == Target {
					true => {
						match Chars.get(End) {
							Some('}') | Some(':') | Some('!') => Count += 1,

							_ => {},
						}
					},

					false => {},
				}

				Position = End.max(Position + 1);
			},

			_ => Position += 1,
		}
	}

	Count
}
