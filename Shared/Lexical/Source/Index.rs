//! # Lexical::Index: the declaration lookup index
//!
//! ## What this is
//!
//! Maps from an atom or shape name to its declaration, built once per block so
//! the folder resolves a pipe step without scanning every declaration.
//!
//! ## Why it exists
//!
//! A block with many shapes and atoms previously did a linear scan per pipe
//! step; every macro invocation paid it again. One map per block keeps lookup
//! proportional to the name, not to the declaration count.
//!
//! ## What it refuses
//!
//! - An arity-blind atom hit: atoms are keyed by name and filtered by arity.
//! - A mutable view: the index borrows the declarations and never owns them.

use std::collections::BTreeMap;

use crate::Block::Declaration;

/// A borrowed lookup over one block's atoms and shapes.
pub struct Index<'a> {
	/// Atoms grouped by name; a name may carry several arities.
	pub Atom:BTreeMap<&'a str, Vec<&'a Declaration>>,

	/// Shapes by name.
	pub Shape:BTreeMap<&'a str, &'a Declaration>,
}

impl<'a> Index<'a> {
	/// Build an index over the block's atom and shape declarations.
	pub fn New(Atom:&'a [Declaration], Shape:&'a [&'a Declaration]) -> Self {
		let mut Atom_Map:BTreeMap<&'a str, Vec<&'a Declaration>> =
			BTreeMap::new();

		for Each in Atom {
			Atom_Map.entry(Each.Name.as_str()).or_default().push(Each);
		}

		let mut Shape_Map:BTreeMap<&'a str, &'a Declaration> = BTreeMap::new();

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
