//! # Graph::Structure::Connective::Neighbors: Connective::Neighbors

impl Connective {
	/// The nodes directly connected to a node by any edge.
	pub fn Neighbors(&self, Node:&Node) -> Vec<&Node> {
		let mut Out = Vec::new();

		for Each in &self.Connections {
			if let Some(Target) = if &Each.From == Node {
				Some(&Each.To)
			} else if &Each.To == Node {
				Some(&Each.From)
			} else {
				None
			} {
				if !Out.iter().any(|Existing:&&Node| *Existing == Target) {
					Out.push(Target);
				}
			}
		}

		Out
	}
}

use super::StructureConnective as Connective;
use crate::Graph::Vocabulary::Node::VocabularyNode as Node;
