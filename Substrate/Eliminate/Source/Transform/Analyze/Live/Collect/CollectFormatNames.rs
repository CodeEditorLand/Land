//! # Eliminate::Transform::Analyze::Live::Collect::CollectFormatNames: the `{Name}` captures inside one string literal

/// Collect the `{Name}` captures inside one string literal token.
pub(in crate::Transform::Analyze::Live) fn Fn(
	Literal:&str,

	Out:&mut Vec<String>,
) {

	let Trimmed = Literal.trim_start_matches(['r', ' ']);

	let Inner =
		match Trimmed.strip_prefix('"').and_then(|Each| Each.strip_suffix('"'))

		{
			Some(Each) => Each,

			None => return,
		};

	let Chars:Vec<char> = Inner.chars().collect();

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

				match Name.is_empty() {
					true => {},

					false => super::PushName::Fn(&Name, Out),
				}

				Position = End;
			},

			_ => Position += 1,
		}
	}
}
