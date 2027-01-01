//! # Lexical::Lexeme::Token::Capitalise: Capitalise

/// Capitalises the first character and keeps the rest unchanged.
pub fn Fn(Text: &str) -> String {
	let mut Chars = Text.chars();

	match Chars.next() {
		Some(First) => {
			First.to_uppercase().collect::<String>() + Chars.as_str()
		},

		None => String::new(),
	}
}
