//! # Lexical::Pipeline::Table::Check_Panic: Check_Panic

pub(in crate::Pipeline::Table) fn Fn(
	Name: &str,

	Pieces: &[Piece::LexemePiece],
) -> Result<(), String> {
	let mut Previous: Option<String> = None;

	let mut Index = 0;

	while Index < Pieces.len() {
		match &Pieces[Index] {
			Piece::LexemePiece::Group(Group) => Fn(Name, &Group.Pieces)?,

			Piece::LexemePiece::Leaf(Leaf) => {
				let Text = Leaf.Text.as_str();

				if Leaf.Kind
					== crate::Lexeme::Piece::Token::Kind::TokenKindEnum::Ident
				{
					if matches!(
						Text,
						"panic" | "todo" | "unimplemented" | "unreachable"
					) {
						if let Some(Piece::LexemePiece::Leaf(Next)) =
							Pieces.get(Index + 1)
						{
							if Next.Text == "!" {
								return Err(format!(
									"lexeme `{Name}` uses forbidden panic \
									 token `{Text}!`; return a refusal or \
									 call `Fatal`/`Invariant`"
								));
							}
						}
					}

					if matches!(
						Text,
						"expect" | "unwrap" | "expect_err" | "unwrap_err"
					) && Previous.as_deref() == Some(".")
					{
						return Err(format!(
							"lexeme `{Name}` uses forbidden panic token \
							 `.{Text}`; return a refusal or call \
							 `Fatal`/`Invariant`"
						));
					}
				}

				if !Leaf.Trivia() {
					Previous = Some(Leaf.Text.clone());
				}
			},
		}

		Index += 1;
	}

	Ok(())
}

use crate::Lexeme::Piece;
