//! # Graph::Structure::Cell::Attribute: Cell::Attribute

impl Cell {
	/// The cell's attribute by name, if present.
	pub fn Attribute(&self, Name:&str) -> Option<&Attribute> {
		self.Attributes.iter().find(|Each| Each.Name == Name)
	}
}

use super::StructureCell as Cell;
use crate::Graph::Structure::Attribute::StructureAttribute as Attribute;
