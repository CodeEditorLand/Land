//! # Graph::Vocabulary::Node::Key: Node::Key

impl Node {
	/// The canonical key used for ordering and hashing.
	pub fn Key(&self) -> String { format!("{}:{}", self.Kind(), self.Name()) }
}

use super::VocabularyNode as Node;
