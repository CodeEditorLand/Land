//! # Graph::Structure::Connective::Has: Connective::Has

impl Connective {
	/// Whether a node is present.
	pub fn Has(&self, Node:&Node) -> bool {
		self.Nodes.iter().any(|Each| Each == Node)
	}
}

use super::StructureConnective as Connective;
use crate::Graph::Vocabulary::Node::VocabularyNode as Node;
