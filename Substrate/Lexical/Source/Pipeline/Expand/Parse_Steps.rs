//! # Lexical::Pipeline::Expand::Parse_Steps: Parse_Steps

/// Parse the steps after the first pipe separator.
pub(in crate::Pipeline::Expand) fn Fn(
	Steps: &[Piece],
) -> Result<Vec<Step>, String> {
	let mut Cursor = Cursor::DeclareCursor::New(Steps);

	let mut Output = Vec::new();

	loop {
		let (Name, Span) = match Cursor.Next() {
			Some(Piece::Leaf(Leaf)) if Leaf.Kind == Kind::Ident => {
				(Leaf.Text.clone(), Leaf.Span)
			},

			_ => return Err(String::from("expected a pipe step name")),
		};

		let mut Argument = Vec::new();

		if let Some(Group) = Cursor.Eat_Group() {
			match Group.Delimiter {
				Delimiter::Parenthesis => {
					Argument =
						crate::Declare::Block::Argument::Fn(&Group.Pieces);
				},

				_ => {
					return Err(format!(
						"pipe step `{Name}` arguments must be in `( ... )`"
					));
				},
			}
		}

		Output.push(Step { Argument, Name, Span });

		let Is_Bar = Cursor.Peek_Text("|")
			&& matches!(
				Cursor.Peek_N(1),

				Some(Piece::Leaf(Leaf)) if Leaf.Text == ">"
			);

		if Is_Bar {
			Cursor.Eat_Text("|");

			Cursor.Eat_Text(">");
		} else if Cursor.Eat_Ident("Then") {
		} else {
			break;
		}
	}

	match Cursor.Done() {
		true => Ok(Output),

		false => Err(String::from("trailing tokens after the pipe")),
	}
}

use proc_macro2::Span;

use crate::{
	Declare::Cursor,
	Lexeme::Piece::{
		LexemePiece as Piece,
		Token::{
			Delimiter::TokenDelimiter as Delimiter,
			Kind::TokenKindEnum as Kind,
		},
	},
	Pipeline::Expand::Step::ExpandStepRow as Step,
};
