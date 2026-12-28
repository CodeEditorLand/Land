//! # Graph::Structure::Cell::Has_Attribute: Cell::Has_Attribute

impl Cell {

	/// Whether the cell declares an attribute with the given name.
	pub fn Has_Attribute(&self, Name:&str) -> bool {
		self.Attribute(Name).is_some()
	}
}

use super::Struct as Cell;

use crate::Graph::Structure::Attribute::Struct as Attribute;
