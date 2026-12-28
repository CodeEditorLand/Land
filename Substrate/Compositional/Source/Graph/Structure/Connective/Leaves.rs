//! # Graph::Structure::Connective::Leaves: Connective::Leaves

impl Connective {

	/// Nodes with no outgoing connection.
	pub fn Leaves(&self) -> Vec<&Node> {
		self.Nodes.iter().filter(|Each| self.Out(Each).is_empty()).collect()
	}
}

use super::Struct as Connective;

use crate::Graph::Vocabulary::Node::Enum as Node;
