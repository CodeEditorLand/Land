//! # Lexical::Lexeme::Token::Tokens: Tokens

/// Splits a PascalCase name into lowercase tokens.
pub fn Fn(Name: &str) -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	let mut Current = String::new();

	for Char in Name.chars() {
		if Char.is_uppercase() && !Current.is_empty() {
			Out.push(Current.to_lowercase());

			Current.clear();
		}

		if Char.is_alphanumeric() {
			Current.push(Char);
		}
	}

	if !Current.is_empty() {
		Out.push(Current.to_lowercase());
	}

	Out
}
