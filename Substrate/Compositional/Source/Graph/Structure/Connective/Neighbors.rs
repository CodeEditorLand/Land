//! # Graph::Structure::Connective::Neighbors: Connective::Neighbors

/// The nodes directly connected to a node by any edge.
pub fn Fn<'a>(Connective: &'a super::Struct, Node: &Node) -> Vec<&'a Node> {
	let mut Out = Vec::new();

	for Each in &Connective.Body.Connections {
		if let Some(Target) = if &Each.Body.From == Node {
			Some(&Each.Body.To)
		} else if &Each.Body.To == Node {
			Some(&Each.Body.From)
		} else {
			None
		} {
			if !Out.iter().any(|Existing: &&Node| *Existing == Target) {
				Out.push(Target);
			}
		}
	}

	Out
}

use crate::Graph::Vocabulary::Node::Struct as Node;
