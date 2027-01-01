//! # Graph::Structure::Connective::Subgraph: Connective::Subgraph

/// The induced subgraph over `Keep`: the kept nodes and every connection
/// whose both endpoints are kept, folded and validated.
pub fn Fn(
	Connective: &super::Struct,

	Keep: &[Node],
) -> Result<super::Struct, Fold_Error> {
	let Connections: Vec<Connection> = Connective
		.Body
		.Connections
		.iter()
		.filter(|Each| {
			Keep.contains(&Each.Body.From) && Keep.contains(&Each.Body.To)
		})
		.cloned()
		.collect();

	super::Fold::Fn(
		{
			let Eliminated: Vec<Node> = Connective
				.Body
				.Nodes
				.iter()
				.filter(|Each| Keep.iter().any(|One| One == *Each))
				.cloned()
				.collect();

			Eliminated
		},
		Connections,
	)
}

use crate::Graph::{
	Structure::{
		Connection::Struct as Connection,
		Fold_Error::StructureFold_Error as Fold_Error,
	},
	Vocabulary::Node::Struct as Node,
};
