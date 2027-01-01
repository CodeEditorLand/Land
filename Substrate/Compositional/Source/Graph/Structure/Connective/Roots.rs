//! # Graph::Structure::Connective::Roots: Connective::Roots

/// Nodes with no incoming connection.
pub fn Fn(Connective:&super::Struct) -> Vec<&Node> {

	Connective
		.Body
		.Nodes
		.iter()
		.filter(|Each| super::In::Fn(Connective, Each).is_empty())
		.collect()
}

use crate::Graph::Vocabulary::Node::Struct as Node;
