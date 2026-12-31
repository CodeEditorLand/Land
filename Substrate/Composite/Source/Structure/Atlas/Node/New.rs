//! # Composite::Structure::Atlas::Node::New: Node::New

impl Node {
	/// Build one node with sorted attributes.
	pub fn New(
		ID:&str,

		Kind:&str,

		Parent:Option<&str>,

		Attributes:&[(&str, &str)],
	) -> Self {
		let mut Attributes:Vec<(String, String)> = Attributes
			.iter()
			.map(|(Key, Value)| (Key.to_string(), Value.to_string()))
			.collect();

		Attributes.sort_by(|Left, Right| Left.0.cmp(&Right.0));

		Self {
			ID:ID.to_string(),

			Kind:Kind.to_string(),

			Parent:Parent.map(ToString::to_string),

			Attributes,
		}
	}
}

use super::AtlasNode as Node;
use crate::Structure::Atlas::Attributes::Fn as Attributes;
