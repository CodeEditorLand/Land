//! # Graph::Fold::Find_Cycle: Find_Cycle

/// Find a cycle in the directed graph using a three-colour DFS.
pub(in crate::Graph) fn Fn(
	Nodes:&[Node],

	Connections:&[Connection],
) -> Option<Vec<String>> {
	let mut Adjacency:BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	for Node in Nodes {
		Adjacency.entry(Node.Key()).or_default();
	}

	for Connection in Connections {
		Adjacency
			.entry(Connection.From.Key())
			.or_default()
			.push(Connection.To.Key());
	}

	let mut Colour:BBTreeMap<String, u8> = BBTreeMap::new();

	let mut Path = Vec::new();

	for Node in Adjacency.keys() {
		if Colour.get(Node).copied().unwrap_or(0) == 0 {
			if let Some(Cycle) = Visit(Node, &Adjacency, &mut Colour, &mut Path)
			{
				return Some(Cycle);
			}
		}
	}

	None
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::Graph::{
	Fold::Visit::Fn as Visit,
	Structure::Connection::StructureConnection as Connection,
	Vocabulary::Node::VocabularyNode as Node,
};
