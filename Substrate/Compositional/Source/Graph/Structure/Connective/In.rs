//! # Graph::Structure::Connective::In: Connective::In

/// Every connection whose destination is the node.
pub fn Fn<'a>(
	Connective: &'a super::Struct,

	Node: &Node,
) -> Vec<&'a Connection> {
	Connective
		.Body
		.Connections
		.iter()
		.filter(|Each| &Each.Body.To == Node)
		.collect()
}

use crate::Graph::{
	Structure::Connection::Struct as Connection,
	Vocabulary::Node::Struct as Node,
};
