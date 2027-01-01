//! # Lexical::Declare::Index::Atom: Atom

impl<'a> super::DeclareIndex<'a> {
	/// Find an atom by name and argument arity.
	pub fn Atom(&self, Name: &str, Arity: usize) -> Option<&'a Declaration> {
		self.Atom.get(Name).and_then(|List| {
			List.iter().copied().find(|Each| Each.Body.Parameter.len() == Arity)
		})
	}
}

use bbtree::unsync::BBTreeMap;

use crate::Declare::Block::Declaration::BlockDeclaration as Declaration;
