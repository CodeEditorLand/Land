//! # Lexical::Declare::Folder::Fold: Fold

impl<'a> super::DeclareFolder<'a> {

	/// The template of one shape, composed from atoms and shapes.
	pub fn Fold(&self, Shape:&Declaration) -> Result<Vec<Piece>, String> {
		self.Resolve(Shape, &mut Vec::new())
	}
}

use crate::{
	Declare::Block::Declaration::BlockDeclaration as Declaration,
	Lexeme::Piece::LexemePiece as Piece,
};
