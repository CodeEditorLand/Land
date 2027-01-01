//! # Composite::Foundation::Coordinate::Coordinate::New: Coordinate::New

/// Build a coordinate row from segments.
pub fn Fn(Segments: Vec<String>) -> super::Struct {
	let ID = Segments.join("/");

	let mut Row = super::CoordinateKind::Row_Of(ID, super::Body { Segments });

	Row.Origin = ::Carrier::OriginFields {
		Generator: String::from("Composite::Foundation"),
		..Default::default()
	};

	Row
}

use ::Carrier::ContainerRow;
