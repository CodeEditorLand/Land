//! # Lexical::Lexeme::Token::Same: Same

/// True when two tokens are equal or differ only by a plural suffix.
pub fn Fn(A: &str, B: &str) -> bool {
	if A == B {
		return true;
	}

	for (Short, Long) in [(A, B), (B, A)] {
		if format!("{}s", Short) == Long || format!("{}es", Short) == Long {
			return true;
		}
	}

	false
}
