//! # Lexical::Lexeme::Token::Key: Key

/// The whole-name key: lowercase alphanumeric, `provide`/`prepare` prefix
/// removed.
pub fn Fn(Name: &str) -> String {
	let Lower = Name.to_lowercase();

	Lower
		.strip_prefix("provide")
		.or_else(|| Lower.strip_prefix("prepare"))
		.unwrap_or(&Lower)
		.chars()
		.filter(|Char| Char.is_alphanumeric())
		.collect()
}
