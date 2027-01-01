//! # Graph::Structure::Cell::Attribute: Cell::Attribute

/// The cell's attribute by name, if present.
pub fn Fn<'a>(Cell: &'a super::Struct, Name: &str) -> Option<&'a Attribute> {
	Cell.Body.Attributes.iter().find(|Each| Each.Body.Name == Name)
}

use crate::Graph::Structure::Attribute::Struct as Attribute;
