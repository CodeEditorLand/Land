//! # Lexical::Test::Token::Key_Drops_Provider_Prefix_And_Keeps_Alphanumerics: key drops provider prefix and keeps alphanumerics

#[test]
fn Fn() {
	assert_eq!(Key("ProvideDefinition"), "definition");

	assert_eq!(Key("PrepareCallHierarchy"), "callhierarchy");

	assert_eq!(Key("Type-Definition"), "typedefinition");
}

use Lexical::Lexeme::Token::{
	Key::Fn as Key,
	Same::Fn as Same,
	Tokens::Fn as Tokens,
};
