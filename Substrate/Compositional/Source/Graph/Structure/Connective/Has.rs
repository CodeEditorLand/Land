//! # Graph::Structure::Connective::Has: Connective::Has

/// Whether a node is present.
pub fn Fn(Connective: &super::Struct, Node: &Node) -> bool {
	Connective.Body.Nodes.iter().any(|Each| Each == Node)
}

use crate::Graph::Vocabulary::Node::Struct as Node;
