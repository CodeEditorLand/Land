//! # Graph::Structure::Cell::Empty: Cell::Empty

/// Build an empty cell row with only an identity.
pub fn Fn(ID: &str) -> super::Struct {
	let mut Row = super::CellKind::Row_Of(
		ID.to_string(),
		super::Body {
			Attributes: Vec::new(),

			Bitstream: String::new(),

			Body: String::new(),

			ID: ID.to_string(),

			Ports: Vec::new(),
		},
	);

	Row.Origin = ::Carrier::OriginFields {
		Generator: String::from("Compositional::Graph::Structure::Cell"),
		..Default::default()
	};

	Row
}

use ::Carrier::ContainerRow;
