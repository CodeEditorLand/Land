//! # Graph::Structure::Connective::Out: Connective::Out

/// Every connection whose source is the node.
pub fn Fn<'a>(
	Connective: &'a super::Struct,

	Node: &Node,
) -> Vec<&'a Connection> {
	Connective
		.Body
		.Connections
		.iter()
		.filter(|Each| &Each.Body.From == Node)
		.collect()
}

use crate::Graph::{
	Structure::Connection::Struct as Connection,
	Vocabulary::Node::Struct as Node,
};
