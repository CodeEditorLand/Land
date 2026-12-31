//! # Graph::Structure::Attribute: Attribute

/// One attribute on a cell.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StructureAttribute {
	/// The attribute name.
	pub Name:String,

	/// The attribute value.
	pub Value:String,
}

pub mod Check;

pub mod New;

pub mod Parse;

pub mod Text;
