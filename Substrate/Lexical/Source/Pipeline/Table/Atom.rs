//! # Lexical::Pipeline::Table::Atom: Atom

use crate::Lexeme::Piece as Piece;

/// One granular atom row.
#[derive(Debug, Clone)]
pub struct Struct {
	/// The atom name.
	pub Name:String,

	/// Its parameter names.
	pub Parameter:Vec<String>,

	/// Its template pieces (`#Input` and `#Param` holes).
	pub Template:Vec<Piece::Enum>,
}
