//! # Lexical::Test::Token::Tokens_Splits_PascalCase_Into_Lowercase: tokens splits pascal case into lowercase

#[test]
fn Fn() {
	assert_eq!(Tokens("openTextDocument"), vec!["open", "text", "document"]);

	assert_eq!(Tokens("VSCodeAPI"), vec!["v", "s", "code", "a", "p", "i"]);

	assert_eq!(Tokens("ProvideDefinition"), vec!["provide", "definition"]);
}

use Lexical::Lexeme::Token::{
	Key::Fn as Key,
	Same::Fn as Same,
	Tokens::Fn as Tokens,
};
