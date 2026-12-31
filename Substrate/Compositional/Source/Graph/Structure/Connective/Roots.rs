//! # Graph::Structure::Connective::Roots: Connective::Roots

impl Connective {
	/// Nodes with no incoming connection.
	pub fn Roots(&self) -> Vec<&Node> {
		self.Nodes.iter().filter(|Each| self.In(Each).is_empty()).collect()
	}
}

use super::StructureConnective as Connective;
use crate::Graph::Vocabulary::Node::VocabularyNode as Node;
