//! # Graph::Vocabulary::Node::Key: Node::Key

use super::Enum as Node;

impl Node {
	/// The canonical key used for ordering and hashing.
	pub fn Key(&self) -> String { format!("{}:{}", self.Kind(), self.Name()) }
}
