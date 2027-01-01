//! # Graph::Structure::Port: Port

/// Typed body of one cell port Container row.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Body {
	/// The port name.
	pub Name: String,

	/// The direction from the cell's point of view.
	pub Direction: Port_Direction,

	/// What the port carries.
	pub Kind: Port_Kind,
}

/// Validates one cell port row body.
pub fn Validate_Port(Body: &Body) -> Result<(), String> {
	if Body.Name.is_empty() {
		return Err(String::from("cell port has no name"));
	}

	if !Evidential::Field::Single_Line::Fn(&Body.Name) {
		return Err(format!(
			"cell port `{}` contains a tab, newline or carriage return",
			Body.Name
		));
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(PortKind, "GraphPort", Body, Validate_Port);

/// Canonical cell port Container row alias.
pub type Struct = ::Carrier::Container<PortKind>;

pub mod Check;

pub mod New;

pub mod Parse;

pub mod Text;

use crate::Graph::Vocabulary::{
	Port_Direction::VocabularyPort_Direction as Port_Direction,
	Port_Kind::VocabularyPort_Kind as Port_Kind,
};
