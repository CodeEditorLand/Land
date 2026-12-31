//! # Graph::Structure::Connective::Subgraph: Connective::Subgraph

impl Connective {
	/// The induced subgraph over `Keep`: the kept nodes and every connection
	/// whose both endpoints are kept, folded and validated.
	pub fn Subgraph(&self, Keep:&[Node]) -> Result<Self, Fold_Error> {
		let Connections:Vec<Connection> = self
			.Connections
			.iter()
			.filter(|Each| Keep.contains(&Each.From) && Keep.contains(&Each.To))
			.cloned()
			.collect();

		Self::Fold(
			{
				let Eliminated:Vec<Node> = self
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
}

use super::StructureConnective as Connective;
use crate::Graph::{
	Structure::{
		Connection::StructureConnection as Connection,
		Fold_Error::StructureFold_Error as Fold_Error,
	},
	Vocabulary::Node::VocabularyNode as Node,
};
