//! # Lexicon::Cursor: walk a piece list skipping trivia
//!
//! ## What this is
//!
//! A small forward cursor over a piece slice that skips whitespace and
//! comment leaves on every look and step, plus the lookahead the grammar
//! needs (`Peek_N`, identifier and group checks).
//!
//! ## Why it exists
//!
//! The declaration grammar is tiny but must tolerate the trivia a lossless
//! tree keeps. One cursor keeps the skipping rule in one place and gives the
//! parser error messages that name the token it expected.
//!
//! ## What it refuses
//!
//! Nothing: every refusal is reported by the parser that calls the cursor.

use syntax::SyntaxKind;

use crate::Piece::{Group, Leaf, Piece};

/// A forward cursor over a piece slice.
pub struct Struct<'a> {
	/// The pieces being walked.
	pub Pieces:&'a [Piece],

	/// The index of the next piece (may point at trivia).
	pub Index:usize,
}

impl<'a> Struct<'a> {
	/// Start at the first piece.
	pub fn New(Pieces:&'a [Piece]) -> Self {
		Self { Pieces, Index:0 }
	}

	fn Skip(&mut self) {
		while let Some(Piece::Leaf(Leaf)) = self.Pieces.get(self.Index) {
			match Leaf.Trivia() {
				true => self.Index += 1,

				false => break,
			}
		}
	}

	/// The next non-trivia piece.
	pub fn Peek(&mut self) -> Option<&'a Piece> {
		self.Skip();

		self.Pieces.get(self.Index)
	}

	/// The `N`-th next non-trivia piece (0 is the next).
	pub fn Peek_N(&mut self, N:usize) -> Option<&'a Piece> {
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

	/// Consume and return the next non-trivia piece.
	pub fn Next(&mut self) -> Option<&'a Piece> {
		self.Skip();

		let Found = self.Pieces.get(self.Index)?;

		self.Index += 1;

		Some(Found)
	}

	/// The next piece when it is an identifier, with its spelling.
	pub fn Peek_Ident(&mut self) -> Option<&'a str> {
		match self.Peek()? {
			Piece::Leaf(Leaf) if Leaf.Kind == SyntaxKind::IDENT => {
				Some(Leaf.Text.as_str())
			},

			_ => None,
		}
	}

	/// Consume the next piece when it is the named identifier.
	pub fn Eat_Ident(&mut self, Text:&str) -> bool {
		match self.Peek_Ident() {
			Some(Found) if Found == Text => {
				self.Index += 1;

				true
			},

			_ => false,
		}
	}

	/// Consume the next piece when it is a leaf with this exact text.
	pub fn Eat_Text(&mut self, Text:&str) -> bool {
		match self.Peek() {
			Some(Piece::Leaf(Leaf)) if Leaf.Text == Text => {
				self.Index += 1;

				true
			},

			_ => false,
		}
	}

	/// Whether the next piece is a leaf with this exact text.
	pub fn Peek_Text(&mut self, Text:&str) -> bool {
		match self.Peek() {
			Some(Piece::Leaf(Leaf)) if Leaf.Text == Text => true,

			_ => false,
		}
	}

	/// Consume the next piece when it is a group, with its delimiter.
	pub fn Eat_Group(&mut self) -> Option<&'a Group> {
		match self.Peek()? {
			Piece::Group(Found) => {
				self.Index += 1;

				Some(Found)
			},

			_ => None,
		}
	}

	/// Whether no non-trivia piece remains.
	pub fn Done(&mut self) -> bool {
		self.Peek().is_none()
	}
}
