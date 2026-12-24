//! # Lexical::Declare::Folder::Fold: Fold

use crate::Declare::Block::Declaration::Struct as Declaration;
use crate::Lexeme::Piece::Enum as Piece;

impl<'a> super::Struct<'a> {
	/// The template of one shape, composed from atoms and shapes.
	pub fn Fold(&self, Shape:&Declaration) -> Result<Vec<Piece>, String> {
		self.Resolve(Shape, &mut Vec::new())
	}
}
