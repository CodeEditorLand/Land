//! # Lexical::Declare::Index::New: New

impl<'a> super::DeclareIndex<'a> {
	/// Build an index over the block's atom and shape declarations.
	pub fn New(Atom: &'a [Declaration], Shape: &'a [&'a Declaration]) -> Self {
		let mut Atom_Map: BBTreeMap<&'a str, Vec<&'a Declaration>> =
			BBTreeMap::new();

		for Each in Atom {
			Atom_Map.entry(Each.Body.Name.as_str()).or_default().push(Each);
		}

		let mut Shape_Map: BBTreeMap<&'a str, &'a Declaration> =
			BBTreeMap::new();

		for Each in Shape {
			Shape_Map.insert(Each.Body.Name.as_str(), Each);
		}

		Self { Atom: Atom_Map, Shape: Shape_Map }
	}
}

use bbtree::unsync::BBTreeMap;

use crate::Declare::Block::Declaration::BlockDeclaration as Declaration;
