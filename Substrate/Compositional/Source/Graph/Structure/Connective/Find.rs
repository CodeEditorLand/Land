//! # Graph::Structure::Connective::Find: Connective::Find

use super::Struct as Connective;
use crate::Graph::Vocabulary::Node::Enum as Node;

impl Connective {
	/// The node with the given canonical key, when present.
	pub fn Find(&self, Key:&str) -> Option<&Node> {
		self.Nodes.iter().find(|Each| Each.Key() == Key)
	}
}
