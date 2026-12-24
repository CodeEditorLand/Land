//! # Lexical::Declare::Block::Pipe: Pipe

/// Parse a pipe of steps separated by `|>` or `Then`.
pub(in crate::Declare::Block) fn Fn(Cursor:&mut Cursor::Struct) -> Result<Vec<Step>, String> {
	let mut Output = Vec::new();

	loop {
		let Name = match Cursor.Next() {
			Some(Piece::Leaf(Leaf)) if Leaf.Kind == Kind::Ident => {
				Leaf.Text.clone()
			},

			_ => return Err(String::from("expected a pipe step name")),
		};

		let mut Argument = Vec::new();

		if let Some(Group) = Cursor.Eat_Group() {
			match Group.Delimiter {
				crate::Lexeme::Piece::Token::Delimiter::Enum::Parenthesis => {
					Argument = crate::Declare::Block::Argument::Fn(&Group.Pieces);
				},

				_ => {
					return Err(format!(
						"pipe step `{Name}` arguments must be in `( ... )`"
					));
				},
			}
		}

		Output.push(Step { Argument, Name });

		let Is_Bar = Cursor.Peek_Text("|")
			&& matches!(Cursor.Peek_N(1), Some(Piece::Leaf(Leaf)) if Leaf.Text == ">");

		if Is_Bar {
			Cursor.Eat_Text("|");

			Cursor.Eat_Text(">");
		} else if Cursor.Eat_Ident("Then") {
		} else {
			break;
		}
	}

	Ok(Output)
}

use crate::Declare::Block::Step::Struct as Step;
use crate::Lexeme::Piece::Token::Kind::Enum as Kind;
use crate::Lexeme::Piece::Enum as Piece;
use crate::Declare::Cursor as Cursor;
