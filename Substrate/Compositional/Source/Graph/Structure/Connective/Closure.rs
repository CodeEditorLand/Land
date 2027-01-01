//! # Graph::Structure::Connective::Closure: Connective::Closure

/// The transitive dependency closure of a node: the node itself plus every
/// node reachable from it through `Requires`, `Uses`, `Includes` or
/// `Provides` edges.
pub fn Fn(Connective:&super::Struct, Start:&Node) -> Vec<Node> {

	let mut Seen = vec![Start.clone()];

	let mut Index = 0;

	while Index < Seen.len() {
		let Current = Seen[Index].clone();

		Index += 1;

		for Each in &Connective.Body.Connections {
			if Each.Body.From != Current {
				continue;
			}

			if !matches!(
				Each.Body.Edge,

				Edge::Requires
					| Edge::Uses
					| Edge::Includes
					| Edge::Provides
			) {
				continue;
			}

			if !Seen.iter().any(|Known| Known == &Each.Body.To) {
				Seen.push(Each.Body.To.clone());
			}
		}
	}

	Seen
}

use crate::Graph::Vocabulary::{Edge::VocabularyEdge as Edge, Node::Struct as Node};
