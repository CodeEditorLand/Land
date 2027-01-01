//! # Composite::Structure::Atlas::Node::New: Node::New

/// Build one node row with sorted attributes and the `Composite::Structure`
/// origin.
pub fn Fn(
	ID: &str,

	Kind: &str,

	Parent: Option<&str>,

	Attributes: &[(&str, &str)],
) -> super::Struct {
	let mut Attributes: Vec<(String, String)> = Attributes
		.iter()
		.map(|(Key, Value)| (Key.to_string(), Value.to_string()))
		.collect();

	Attributes.sort_by(|Left, Right| Left.0.cmp(&Right.0));

	let mut Row = super::AtlasNodeKind::Row_Of(
		ID.to_string(),
		super::Body {
			ID: ID.to_string(),

			Kind: Kind.to_string(),

			Parent: Parent.map(ToString::to_string),

			Attributes,
		},
	);

	Row.Origin = ::Carrier::OriginFields {
		Generator: String::from("Composite::Structure"),
		..Default::default()
	};

	Row
}

use ::Carrier::ContainerRow;
