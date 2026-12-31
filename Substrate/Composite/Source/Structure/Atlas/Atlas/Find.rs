//! # Composite::Structure::Atlas::Atlas::Find: Atlas::Find

impl Atlas {
	/// Find one node by id.
	pub fn Find(&self, ID:&str) -> Option<&Node> {
		self.Nodes.iter().find(|Each| Each.ID == ID)
	}
}

use super::AtlasAtlas as Atlas;
use crate::Structure::Atlas::Node::AtlasNode as Node;
