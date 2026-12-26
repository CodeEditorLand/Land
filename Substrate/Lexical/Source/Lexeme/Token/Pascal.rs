//! # Lexical::Lexeme::Token::Pascal: Pascal

/// Splits on `-`/`_` and capitalises each part.
pub fn Fn(Text:&str) -> String {

	let mut Out = Hosted::Text::Builder::Struct::New();

	for Part in Text.split(['-', '_']) {
		Out.Text(&Capitalise(Part));
	}

	Out.Finish()
}

use crate::Lexeme::Token::Capitalise::Fn as Capitalise;
