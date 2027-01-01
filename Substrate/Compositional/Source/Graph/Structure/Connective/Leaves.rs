//! # Graph::Structure::Connective::Leaves: Connective::Leaves

/// Nodes with no outgoing connection.
pub fn Fn(Connective: &super::Struct) -> Vec<&Node> {
	Connective
		.Body
		.Nodes
		.iter()
		.filter(|Each| super::Out::Fn(Connective, Each).is_empty())
		.collect()
}

use crate::Graph::Vocabulary::Node::Struct as Node;
