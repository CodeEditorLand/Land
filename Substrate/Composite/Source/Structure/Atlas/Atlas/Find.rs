//! # Composite::Structure::Atlas::Atlas::Find: Atlas::Find

use super::Struct as Atlas;
use crate::Structure::Atlas::Node::Struct as Node;

impl Atlas {
	/// Find one node by id.
	pub fn Find(&self, ID:&str) -> Option<&Node> {
		self.Nodes.iter().find(|Each| Each.ID == ID)
	}
}
