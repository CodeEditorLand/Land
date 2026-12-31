//! # Graph::Structure::Connective::In: Connective::In

impl Connective {
	/// Every connection whose destination is the node.
	pub fn In(&self, Node:&Node) -> Vec<&Connection> {
		self.Connections.iter().filter(|Each| &Each.To == Node).collect()
	}
}

use super::StructureConnective as Connective;
use crate::Graph::{
	Structure::Connection::StructureConnection as Connection,
	Vocabulary::Node::VocabularyNode as Node,
};
