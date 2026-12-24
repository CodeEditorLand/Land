//! # Graph::Fold::Visit: Visit

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::Graph::Vocabulary::Node::Enum as Node;
use crate::Graph::Fold::Visit::Fn as Visit;

pub(in crate::Graph) fn Fn(
	Node:&str,

	Adjacency:&BBTreeMap<String, Vec<String>>,

	Colour:&mut BBTreeMap<String, u8>,

	Path:&mut Vec<String>,
) -> Option<Vec<String>> {
	Colour.insert(Node.to_string(), 1);

	Path.push(Node.to_string());

	if let Some(Next) = Adjacency.get(Node) {
		for Target in Next {
			match Colour.get(Target).copied().unwrap_or(0) {
				1 => {
					let Start = Path
						.iter()
						.position(|Each| Each == Target)
						.unwrap_or(0);

					let mut Cycle = Path[Start..].to_vec();

					Cycle.push(Target.clone());

					return Some(Cycle);
				},

				0 => {
					if let Some(Cycle) = Visit(Target, Adjacency, Colour, Path)
					{
						return Some(Cycle);
					}
				},

				_ => {},
			}
		}
	}

	Path.pop();

	Colour.insert(Node.to_string(), 2);

	None
}
