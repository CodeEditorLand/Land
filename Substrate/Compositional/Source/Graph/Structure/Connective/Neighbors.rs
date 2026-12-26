//! # Graph::Structure::Connective::Neighbors: Connective::Neighbors

impl Connective {

	/// The nodes directly connected to a node by any edge.
	pub fn Neighbors(&self, Node:&Node) -> Vec<&Node> {
		let mut Out = Vec::new();

		for Each in &self.Connections {
			let Target = if &Each.From == Node {
				Some(&Each.To)
			} else if &Each.To == Node {
				Some(&Each.From)
			} else {
				None
			};

			if let Some(Target) = Target {
				if !Out.iter().any(|Existing:&&Node| *Existing == Target) {
					Out.push(Target);
				}
			}
		}

		Out
	}
}

use super::Struct as Connective;

use crate::Graph::Vocabulary::Node::Enum as Node;
