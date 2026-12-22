//! # Lexical::Index: the declaration lookup index
//!
//! ## Contract
//!
//! - One map per block MUST map atom/shape name to declaration for folder
//!   lookup.
//! - An arity-blind atom hit MUST be refused (atoms keyed by name and filtered
//!   by arity); a mutable view MUST be refused.
//!
//! ## Limits
//!
//! - Lookup is proportional to name length, not declaration count.
//! - Borrows declarations; never owns them.

use bbtree::unsync::BBTreeMap;

use crate::Block::Declaration;

/// A borrowed lookup over one block's atoms and shapes.
pub struct Index<'a> {

	/// Atoms grouped by name; a name may carry several arities.
	pub Atom:BBTreeMap<&'a str, Vec<&'a Declaration>>,

	/// Shapes by name.
	pub Shape:BBTreeMap<&'a str, &'a Declaration>,
}

impl<'a> Index<'a> {

	/// Build an index over the block's atom and shape declarations.
	pub fn New(Atom:&'a [Declaration], Shape:&'a [&'a Declaration]) -> Self {
		let mut Atom_Map:BBTreeMap<&'a str, Vec<&'a Declaration>> =
			BBTreeMap::new();

		for Each in Atom {
			Atom_Map.entry(Each.Name.as_str()).or_default().push(Each);
		}

		let mut Shape_Map:BBTreeMap<&'a str, &'a Declaration> =
			BBTreeMap::new();

		for Each in Shape {
			Shape_Map.insert(Each.Name.as_str(), Each);
		}

		Self { Atom:Atom_Map, Shape:Shape_Map }
	}

	/// Find an atom by name and argument arity.
	pub fn Atom(&self, Name:&str, Arity:usize) -> Option<&'a Declaration> {
		self.Atom.get(Name).and_then(|List| {
			List.iter().copied().find(|Each| Each.Parameter.len() == Arity)
		})
	}

	/// Find a shape by name.
	pub fn Shape(&self, Name:&str) -> Option<&'a Declaration> {
		self.Shape.get(Name).copied()
	}
}
