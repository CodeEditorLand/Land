//! # Lexical::Pipeline::Table::Atom: Atom

/// One granular atom row.
#[derive(Debug, Clone)]
pub struct TableAtom {
	/// The atom name.
	pub Name: String,

	/// Its parameter names.
	pub Parameter: Vec<String>,

	/// Its template pieces (`#Input` and `#Param` holes).
	pub Template: Vec<Piece::LexemePiece>,
}

use crate::Lexeme::Piece;
