//! # Lexical::Declare::Block::Fn: Fn

/// Parse the pieces inside one `L! { ... }` group.
pub fn Fn(Pieces: &[Piece]) -> Result<Block, String> {
	let mut Cursor = Cursor::DeclareCursor::New(Pieces);

	let mut Local = false;

	let mut Name: Option<String> = None;

	if Cursor.Peek_Ident() == Some("local") {
		Cursor.Eat_Ident("local");

		Local = true;

		if let Some(Word) = Cursor.Peek_Ident() {
			match Word == "atom" || Word == "shape" {
				true => {},

				false => {
					Name = Some(Word.to_string());

					Cursor.Next();
				},
			}
		}
	}

	let mut Entry = Vec::new();

	while !Cursor.Done() {
		Entry.push(Declaration_Fn(&mut Cursor)?);
	}

	Ok(super::New::Fn(Local, Name, Entry))
}

use crate::{
	Declare::{
		Block::{Declaration_Fn::Fn as Declaration_Fn, DeclareBlock as Block},
		Cursor,
	},
	Lexeme::Piece::LexemePiece as Piece,
};
