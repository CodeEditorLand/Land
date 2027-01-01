//! # Composite::Structure::Atlas::Atlas::Find: Atlas::Find

impl Atlas {

	/// Find one node by id.
	pub fn Find(&self, ID:&str) -> Option<&Node::Struct> {
		self.Nodes.iter().find(|Each| Each.Body.ID == ID)
	}
}

use super::AtlasAtlas as Atlas;

use crate::Structure::Atlas::Node;
