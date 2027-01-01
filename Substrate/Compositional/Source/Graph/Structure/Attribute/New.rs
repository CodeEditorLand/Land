//! # Graph::Structure::Attribute::New: Attribute::New

/// Build one attribute row.
pub fn Fn(Name: &str, Value: &str) -> super::Struct {
	let mut Row = super::AttributeKind::Row_Of(
		format!("{Name}:{Value}"),
		super::Body { Name: Name.to_string(), Value: Value.to_string() },
	);

	Row.Origin = ::Carrier::OriginFields {
		Generator: String::from("Compositional::Graph::Structure::Attribute"),
		..Default::default()
	};

	Row
}

use ::Carrier::ContainerRow;
