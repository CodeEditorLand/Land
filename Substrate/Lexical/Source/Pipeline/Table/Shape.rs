//! # Lexical::Pipeline::Table::Shape: Shape

/// One callable shape row.
#[derive(Debug, Clone)]
pub struct TableShapeRow {
	/// Stable declaration-order id (1-based).
	pub ID: u16,

	/// The shape name.
	pub Name: String,

	/// Its parameter names.
	pub Parameter: Vec<String>,

	/// Its folded template pieces.
	pub Template: Vec<Piece::LexemePiece>,

	/// Its composition text for the reference table.
	pub Composition: String,
}

use crate::Lexeme::Piece;
