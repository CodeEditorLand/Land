//! # Lexical::Declare::Block::Parameters: Parameters

use crate::Lexeme::Piece::Token::Kind::Enum as Kind;
use crate::Lexeme::Piece::Enum as Piece;
use crate::Declare::Cursor as Cursor;

/// Parse a comma-separated parameter identifier list.
pub(in crate::Declare::Block) fn Fn(Pieces:&[Piece]) -> Result<Vec<String>, String> {
	let mut Cursor = Cursor::Struct::New(Pieces);

	let mut Output = Vec::new();

	while !Cursor.Done() {
		match Cursor.Next() {
			Some(Piece::Leaf(Leaf)) if Leaf.Kind == Kind::Ident => {
				Output.push(Leaf.Text.clone());
			},

			Some(Piece::Leaf(Leaf)) => {
				return Err(format!(
					"expected a parameter name, got `{}`",
					Leaf.Text
				));
			},

			_ => return Err(String::from("expected a parameter name")),
		}

		if !Cursor.Done() && !Cursor.Eat_Text(",") {
			return Err(String::from("expected `,` between parameters"));
		}
	}

	Ok(Output)
}
