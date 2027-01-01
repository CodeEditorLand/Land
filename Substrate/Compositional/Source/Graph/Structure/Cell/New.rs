//! # Graph::Structure::Cell::New: Cell::New

/// Build one cell row and canonicalize its ports and attributes.
pub fn Fn(
	ID:String,

	mut Ports:Vec<Port>,

	mut Attributes:Vec<Attribute>,

	Body:String,

	Bitstream:String,
) -> super::Struct {

	Ports.sort_by(|Left, Right| {
		(
			Left.Body.Name.as_str(),

			Left.Body.Direction,

			Left.Body.Kind,
		)
			.cmp(&(
				Right.Body.Name.as_str(),

				Right.Body.Direction,

				Right.Body.Kind,
			))
	});

	Attributes.sort_by(|Left, Right| {
		(Left.Body.Name.as_str(), Left.Body.Value.as_str())
			.cmp(&(Right.Body.Name.as_str(), Right.Body.Value.as_str()))
	});

	let mut Row = super::CellKind::Row_Of(
		ID.clone(),

		super::Body { Attributes, Bitstream, Body, ID, Ports },
	);

	Row.Origin = ::Carrier::OriginFields {
		Generator:String::from("Compositional::Graph::Structure::Cell"),
		..Default::default()
	};

	Row
}

use crate::Graph::Structure::{
	Attribute::Struct as Attribute,
	Port::Struct as Port,
};

use ::Carrier::ContainerRow;
