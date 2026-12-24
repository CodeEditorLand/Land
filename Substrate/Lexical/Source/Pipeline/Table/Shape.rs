//! # Lexical::Pipeline::Table::Shape: Shape

use crate::Lexeme::Piece as Piece;

/// One callable shape row.
#[derive(Debug, Clone)]
pub struct Struct {
	/// Stable declaration-order id (1-based).
	pub ID:u16,

	/// The shape name.
	pub Name:String,

	/// Its parameter names.
	pub Parameter:Vec<String>,

	/// Its folded template pieces.
	pub Template:Vec<Piece::Enum>,

	/// Its composition text for the reference table.
	pub Composition:String,
}
