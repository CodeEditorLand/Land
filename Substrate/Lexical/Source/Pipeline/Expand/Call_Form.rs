//! # Lexical::Pipeline::Expand::Call_Form: Call_Form

use proc_macro2::Span;

use crate::Lexeme::Piece::Token::Delimiter::Enum as Delimiter;
use crate::Lexeme::Piece::Token::Kind::Enum as Kind;
use crate::Lexeme::Piece::Enum as Piece;
use crate::Declare::Cursor as Cursor;

/// Parse `Name(Arg, ...)` when the whole input is one call.
pub(in crate::Pipeline::Expand) fn Fn(Input:&[Piece]) -> Option<(String, Span, Vec<Vec<Piece>>)> {
	let mut Cursor = Cursor::Struct::New(Input);

	let Name = Cursor.Peek_Ident()?.to_string();

	let Span = Input
		.iter()
		.find_map(|Each| {
			match Each {
				Piece::Leaf(Leaf) if Leaf.Kind == Kind::Ident => {
					Some(Leaf.Span)
				},

				_ => None,
			}
		})
		.unwrap_or_else(proc_macro2::Span::call_site);

	Cursor.Next();

	let Group = Cursor.Eat_Group()?;

	if Group.Delimiter != Delimiter::Parenthesis {
		return None;
	}

	if !Cursor.Done() {
		return None;
	}

	Some((Name, Span, crate::Declare::Block::Argument::Fn(&Group.Pieces)))
}
