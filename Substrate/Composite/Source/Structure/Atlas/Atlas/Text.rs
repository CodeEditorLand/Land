//! # Composite::Structure::Atlas::Atlas::Text: Atlas::Text

impl Atlas {
	/// The atlas's canonical text.
	pub fn Text(&self) -> String {
		self.Nodes
			.iter()
			.map(Node::Text::Fn)
			.collect::<Vec<String>>()
			.join("\n")
	}
}

use super::AtlasAtlas as Atlas;
use crate::Structure::Atlas::Node;
