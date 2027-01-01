//! # Graph::Fold::Assembly_Graph: Assembly_Graph

/// Fold one assembly graph row: an assembly node uses every named material and
/// connects to a provider node for each required and provided key.
pub fn Fn(
	Assembly: &str,

	Materials: &[String],

	Requires: &[String],

	Provides: &[String],

	Providers: &[(String, String)],
) -> Result<Connective::Struct, Fold_Error> {
	let mut Nodes =
		vec![Node_From_Kind("assembly", Assembly).expect("assembly node")];

	let mut Connections = Vec::new();

	for Each in Materials {
		Nodes.push(Node_From_Kind("material", Each).expect("material node"));

		Connections.push(Connection::New::Fn(
			Node_From_Kind("assembly", Assembly).expect("assembly node"),
			Edge::Uses,
			Node_From_Kind("material", Each).expect("material node"),
		));
	}

	for (Provider, Material) in Providers {
		Nodes
			.push(Node_From_Kind("provider", Provider).expect("provider node"));

		Connections.push(Connection::New::Fn(
			Node_From_Kind("assembly", Assembly).expect("assembly node"),
			Edge::Uses,
			Node_From_Kind("provider", Provider).expect("provider node"),
		));

		Connections.push(Connection::New::Fn(
			Node_From_Kind("provider", Provider).expect("provider node"),
			Edge::Provides,
			Node_From_Kind("material", Material).expect("material node"),
		));
	}

	for Key in Requires {
		Nodes.push(Node_From_Kind("provider", Key).expect("provider node"));

		Connections.push(Connection::New::Fn(
			Node_From_Kind("assembly", Assembly).expect("assembly node"),
			Edge::Requires,
			Node_From_Kind("provider", Key).expect("provider node"),
		));
	}

	for Key in Provides {
		Nodes.push(Node_From_Kind("provider", Key).expect("provider node"));

		Connections.push(Connection::New::Fn(
			Node_From_Kind("assembly", Assembly).expect("assembly node"),
			Edge::Provides,
			Node_From_Kind("provider", Key).expect("provider node"),
		));
	}

	Connective::Fold::Fn(Nodes, Connections)
}

use crate::Graph::{
	Structure::{
		Connection,
		Connective,
		Fold_Error::StructureFold_Error as Fold_Error,
	},
	Vocabulary::{
		Edge::VocabularyEdge as Edge,
		Node::{From_Kind::Fn as Node_From_Kind, Struct as Node},
	},
};
