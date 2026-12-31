//! # Graph::Structure::Connective::Closure: Connective::Closure

impl Connective {
	/// The transitive dependency closure of a node: the node itself plus every
	/// node reachable from it through `Requires`, `Uses`, `Includes` or
	/// `Provides` edges.
	pub fn Closure(&self, Start:&Node) -> Vec<Node> {
		let mut Seen = vec![Start.clone()];

		let mut Index = 0;

		while Index < Seen.len() {
			let Current = Seen[Index].clone();

			Index += 1;

			for Each in &self.Connections {
				if Each.From != Current {
					continue;
				}

				if !matches!(
					Each.Edge,
					Edge::Requires
						| Edge::Uses
						| Edge::Includes
						| Edge::Provides
				) {
					continue;
				}

				if !Seen.iter().any(|Known| Known == &Each.To) {
					Seen.push(Each.To.clone());
				}
			}
		}

		Seen
	}
}

use super::StructureConnective as Connective;
use crate::Graph::Vocabulary::{Edge::VocabularyEdge as Edge, Node::VocabularyNode as Node};
