//! # Lexical::Declare::Index::Shape: Shape

use bbtree::unsync::BBTreeMap;

use crate::Declare::Block::Declaration::Struct as Declaration;

impl<'a> super::Struct<'a> {
	/// Find a shape by name.
	pub fn Shape(&self, Name:&str) -> Option<&'a Declaration> {
		self.Shape.get(Name).copied()
	}
}
