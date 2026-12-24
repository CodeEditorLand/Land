//! # Graph::Fold::Assembly_Graph: Assembly_Graph

use crate::Graph::Vocabulary::Node::Enum as Node;
use crate::Graph::Vocabulary::Edge::Enum as Edge;
use crate::Graph::Structure::Connection::Struct as Connection;
use crate::Graph::Structure::Fold_Error::Enum as Fold_Error;
use crate::Graph::Structure::Connective::Struct as Connective;

/// Fold one assembly graph: an assembly node uses every named material and
/// connects to a provider node for each required and provided key.
pub fn Fn(
	Assembly:&str,

	Materials:&[String],

	Requires:&[String],

	Provides:&[String],

	Providers:&[(String, String)],
) -> Result<Connective, Fold_Error> {
	let mut Nodes = vec![Node::Assembly(Assembly.to_string())];

	let mut Connections = Vec::new();

	for Each in Materials {
		Nodes.push(Node::Material(Each.clone()));

		Connections.push(Connection::New(
			Node::Assembly(Assembly.to_string()),
			Edge::Uses,
			Node::Material(Each.clone()),
		));
	}

	for (Provider, Material) in Providers {
		Nodes.push(Node::Provider(Provider.clone()));

		Connections.push(Connection::New(
			Node::Assembly(Assembly.to_string()),
			Edge::Uses,
			Node::Provider(Provider.clone()),
		));

		Connections.push(Connection::New(
			Node::Provider(Provider.clone()),
			Edge::Provides,
			Node::Material(Material.clone()),
		));
	}

	for Key in Requires {
		Nodes.push(Node::Provider(Key.clone()));

		Connections.push(Connection::New(
			Node::Assembly(Assembly.to_string()),
			Edge::Requires,
			Node::Provider(Key.clone()),
		));
	}

	for Key in Provides {
		Nodes.push(Node::Provider(Key.clone()));

		Connections.push(Connection::New(
			Node::Assembly(Assembly.to_string()),
			Edge::Provides,
			Node::Provider(Key.clone()),
		));
	}

	Connective::Fold(Nodes, Connections)
}
