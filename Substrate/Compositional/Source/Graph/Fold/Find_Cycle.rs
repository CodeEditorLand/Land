//! # Graph::Fold::Find_Cycle: Find_Cycle

/// Find a cycle in the directed graph using a three-colour DFS.
pub(in crate::Graph) fn Fn(
	Nodes: &[Node],

	Connections: &[Connection],
) -> Option<Vec<String>> {
	let mut Adjacency: BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	for Node in Nodes {
		Adjacency.entry(Node_Key(Node)).or_default();
	}

	for Connection in Connections {
		Adjacency
			.entry(Node_Key(&Connection.Body.From))
			.or_default()
			.push(Node_Key(&Connection.Body.To));
	}

	let mut Colour: BBTreeMap<String, u8> = BBTreeMap::new();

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
	Structure::Connection::Struct as Connection,
	Vocabulary::Node::{Key::Fn as Node_Key, Struct as Node},
};
