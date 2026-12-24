//! # Lexical::Lexeme::Render::Text: Text

use crate::Lexeme::Piece::Enum as Piece;

/// Render a piece slice to text.
pub fn Fn(Pieces:&[Piece]) -> String {
	let mut Output = Hosted::Text::Builder::Struct::New();

	for Each in Pieces {
		match Each {
			Piece::Leaf(Leaf) => {
				Output.Text(&Leaf.Text);
			},

			Piece::Group(Group) => {
				Output.Text(Group.Delimiter.Open());

				Output.Text(&Fn(&Group.Pieces));

				Output.Text(Group.Delimiter.Close());
			},
		}
	}

	Output.Finish()
}
