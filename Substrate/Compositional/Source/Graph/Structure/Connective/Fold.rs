//! # Graph::Structure::Connective::Fold: Connective::Fold

impl Connective {
	/// Build and fold a graph. Order of inputs does not change the output.
	pub fn Fold(
		Nodes:Vec<Node>,

		Connections:Vec<Connection>,
	) -> Result<Self, Fold_Error> {
		let mut Nodes = Nodes;

		Nodes.sort_by_key(|Each| Each.Key());

		Nodes.dedup();

		for Node in &Nodes {
			if let Err(Why) = Node.Check() {
				return Err(Fold_Error::Unnamed(Why));
			}
		}

		let mut Connections = Connections;

		Connections.sort_by_key(|Each| Each.Key());

		Connections.dedup();

		for Connection in &Connections {
			if !Nodes.contains(&Connection.From) {
				return Err(Fold_Error::Dangling(Connection.From.Key()));
			}

			if !Nodes.contains(&Connection.To) {
				return Err(Fold_Error::Dangling(Connection.To.Key()));
			}
		}

		if let Some(Cycle) = Find_Cycle(&Nodes, &Connections) {
			return Err(Fold_Error::Cycle(Cycle));
		}

		let Text = Canonical(&Nodes, &Connections);

		Ok(Self { Connections, Digest:Digest_Of(&Text), Nodes })
	}
}

use super::StructureConnective as Connective;
use crate::Graph::{
	Fold::{
		Canonical::Fn as Canonical,
		Digest_Of::Fn as Digest_Of,
		Find_Cycle::Fn as Find_Cycle,
	},
	Structure::{
		Connection::StructureConnection as Connection,
		Fold_Error::StructureFold_Error as Fold_Error,
	},
	Vocabulary::{Digest::VocabularyDigest as Digest, Node::VocabularyNode as Node},
};
