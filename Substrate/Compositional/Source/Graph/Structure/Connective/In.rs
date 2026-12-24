//! # Graph::Structure::Connective::In: Connective::In

use super::Struct as Connective;
use crate::Graph::Vocabulary::Node::Enum as Node;
use crate::Graph::Structure::Connection::Struct as Connection;

impl Connective {
	/// Every connection whose destination is the node.
	pub fn In(&self, Node:&Node) -> Vec<&Connection> {
		self.Connections.iter().filter(|Each| &Each.To == Node).collect()
	}
}
