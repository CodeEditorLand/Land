//! # Lexical::Test::Token::Same_Accepts_Exact_And_Plural_Pairs: same accepts exact and plural pairs

#[test]
fn Fn() {
	assert!(Same("lens", "lens"));

	assert!(Same("lens", "lenses"));

	assert!(Same("ranges", "range"));

	assert!(!Same("lens", "range"));
}

use Lexical::Lexeme::Token::{
	Key::Fn as Key,
	Same::Fn as Same,
	Tokens::Fn as Tokens,
};
