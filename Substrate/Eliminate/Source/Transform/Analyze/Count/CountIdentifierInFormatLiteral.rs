//! # Eliminate::Transform::Analyze::Count::CountIdentifierInFormatLiteral: implicit format captures

/// Count the implicit `{Target}` captures inside one format literal.
pub(super) fn Fn(Literal:&str, Target:&str) -> usize {

	match Literal.starts_with('"') || Literal.starts_with('r') {
		true => {},

		false => return 0,
	}

	let Inner:&str = match Literal.starts_with('"') {
		true => &Literal[1..Literal.len().saturating_sub(1)],

		false => Literal,
	};

	let SearchFor = format!("{{{Target}");

	let mut Count = 0;

	let Bytes = Inner.as_bytes();

	let Pattern = SearchFor.as_bytes();

	let mut Position = 0usize;

	while Position + Pattern.len() <= Bytes.len() {
		match Bytes[Position..].starts_with(Pattern) {
			true => {
				match Position > 0 && Bytes[Position - 1] == b'{' {
					true => {},

					false => {
						let After = &Bytes[Position + Pattern.len()..];

						match After.first() {
							Some(Next) => {
								match *Next == b'}'
									|| *Next == b':'
									|| *Next == b'!'
								{
									true => Count += 1,

									false => {},
								}
							},

							None => {},
						}
					},
				}
			},

			false => {},
		}

		Position += 1;
	}

	Count
}
