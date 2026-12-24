//! # Graph::Structure::Connective::Out: Connective::Out

impl Connective {
	/// Every connection whose source is the node.
	pub fn Out(&self, Node:&Node) -> Vec<&Connection> {
		self.Connections.iter().filter(|Each| &Each.From == Node).collect()
	}
}

use super::Struct as Connective;
use crate::Graph::Vocabulary::Node::Enum as Node;
use crate::Graph::Structure::Connection::Struct as Connection;
