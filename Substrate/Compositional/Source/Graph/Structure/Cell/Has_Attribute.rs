//! # Graph::Structure::Cell::Has_Attribute: Cell::Has_Attribute

/// Whether the cell declares an attribute with the given name.
pub fn Fn(Cell: &super::Struct, Name: &str) -> bool {
	Attribute(Cell, Name).is_some()
}

use crate::Graph::Structure::Cell::Attribute::Fn as Attribute;
