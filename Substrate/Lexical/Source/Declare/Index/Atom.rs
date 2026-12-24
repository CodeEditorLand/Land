//! # Lexical::Declare::Index::Atom: Atom

use bbtree::unsync::BBTreeMap;

use crate::Declare::Block::Declaration::Struct as Declaration;

impl super::Struct {
	/// Find an atom by name and argument arity.
	pub fn Atom(&self, Name:&str, Arity:usize) -> Option<&'a Declaration> {
		self.Atom.get(Name).and_then(|List| {
			List.iter().copied().find(|Each| Each.Parameter.len() == Arity)
		})
	}
}
