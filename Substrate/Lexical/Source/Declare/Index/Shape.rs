//! # Lexical::Declare::Index::Shape: Shape

impl<'a> super::DeclareIndex<'a> {
	/// Find a shape by name.
	pub fn Shape(&self, Name: &str) -> Option<&'a Declaration> {
		self.Shape.get(Name).copied()
	}
}

use bbtree::unsync::BBTreeMap;

use crate::Declare::Block::Declaration::BlockDeclaration as Declaration;
