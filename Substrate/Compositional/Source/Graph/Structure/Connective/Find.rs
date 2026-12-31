//! # Graph::Structure::Connective::Find: Connective::Find

impl Connective {
	/// The node with the given canonical key, when present.
	pub fn Find(&self, Key:&str) -> Option<&Node> {
		self.Nodes.iter().find(|Each| Each.Key() == Key)
	}
}

use super::StructureConnective as Connective;
use crate::Graph::Vocabulary::Node::VocabularyNode as Node;
