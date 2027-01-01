//! # Graph::Vocabulary::Node::Name: Node::Name

/// The node's name, independent of its kind.
pub fn Fn(Node: &super::Struct) -> &str { &Node.Body.Name }
