//! # Lexical::Declare::Cursor::Peek_N: Peek_N

impl<'a> super::DeclareCursor<'a> {
	/// The `N`-th next non-trivia piece (0 is the next).
	pub fn Peek_N(&mut self, N: usize) -> Option<&'a Piece> {
		self.Skip();

		let mut Seen = 0usize;

		let mut Index = self.Index;

		while let Some(Piece) = self.Pieces.get(Index) {
			match Piece {
				Piece::Leaf(Leaf) if Leaf.Trivia() => {
					Index += 1;
				},

				Other => {
					match Seen == N {
						true => return Some(Other),

						false => {
							Seen += 1;

							Index += 1;
						},
					}
				},
			}
		}

		None
	}
}

use crate::Lexeme::Piece::LexemePiece as Piece;
