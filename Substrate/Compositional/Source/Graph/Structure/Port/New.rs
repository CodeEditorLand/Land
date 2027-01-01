//! # Graph::Structure::Port::New: Port::New

/// Build a typed port row.
pub fn Fn(
	Name: &str,

	Direction: Port_Direction,

	Kind: Port_Kind,
) -> super::Struct {
	let mut Row = super::PortKind::Row_Of(
		Name.to_string(),
		super::Body { Direction, Kind, Name: Name.to_string() },
	);

	Row.Origin = ::Carrier::OriginFields {
		Generator: String::from("Compositional::Graph::Structure::Port"),
		..Default::default()
	};

	Row
}

use ::Carrier::ContainerRow;

use crate::Graph::Vocabulary::{
	Port_Direction::VocabularyPort_Direction as Port_Direction,
	Port_Kind::VocabularyPort_Kind as Port_Kind,
};
