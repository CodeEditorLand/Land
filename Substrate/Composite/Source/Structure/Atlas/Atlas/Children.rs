//! # Composite::Structure::Atlas::Atlas::Children: Atlas::Children

impl Atlas {
	/// Direct children of `ID`, sorted by id.
	pub fn Children(&self, ID:&str) -> Vec<&Node> {
		self.Nodes
			.iter()
			.filter(|Each| Each.Parent.as_deref() == Some(ID))
			.collect()
	}
}

use super::AtlasAtlas as Atlas;
use crate::Structure::Atlas::Node::AtlasNode as Node;
