//! # Graph::Vocabulary::Node::Key: Node::Key

/// The canonical key used for ordering and hashing.
pub fn Fn(Node: &super::Struct) -> String {
	format!("{}:{}", super::Kind::Fn(Node), super::Name::Fn(Node))
}
