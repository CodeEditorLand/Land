//! # Graph::Structure::Connective::Fold: Connective::Fold

/// Build and fold a graph row. Order of inputs does not change the output.
pub fn Fn(
	Nodes: Vec<Node>,

	Connections: Vec<Connection>,
) -> Result<super::Struct, Fold_Error> {
	let mut Nodes = Nodes;

	Nodes.sort_by_key(Node_Key);

	Nodes.dedup();

	for Node in &Nodes {
		if let Err(Why) = Node_Check(Node) {
			return Err(Fold_Error::Unnamed(Why));
		}
	}

	let mut Connections = Connections;

	Connections.sort_by_key(Connection_Key);

	Connections.dedup();

	for Connection in &Connections {
		if !Nodes.iter().any(|Known| Known == &Connection.Body.From) {
			return Err(Fold_Error::Dangling(Node_Key(&Connection.Body.From)));
		}

		if !Nodes.iter().any(|Known| Known == &Connection.Body.To) {
			return Err(Fold_Error::Dangling(Node_Key(&Connection.Body.To)));
		}
	}

	if let Some(Cycle) = Find_Cycle(&Nodes, &Connections) {
		return Err(Fold_Error::Cycle(Cycle));
	}

	let Text = Canonical(&Nodes, &Connections);

	let Digest = Digest_Of(&Text);

	let mut Row = super::ConnectiveKind::Row_Of(
		Digest.clone(),
		super::Body { Connections, Digest, Nodes },
	);

	Row.Origin = ::Carrier::OriginFields {
		Generator: String::from("Compositional::Graph::Structure::Connective"),
		..Default::default()
	};

	Ok(Row)
}

use ::Carrier::ContainerRow;

use crate::Graph::{
	Fold::{
		Canonical::Fn as Canonical,
		Digest_Of::Fn as Digest_Of,
		Find_Cycle::Fn as Find_Cycle,
	},
	Structure::{
		Connection::{Key::Fn as Connection_Key, Struct as Connection},
		Fold_Error::StructureFold_Error as Fold_Error,
	},
	Vocabulary::Node::{
		Check::Fn as Node_Check,
		Key::Fn as Node_Key,
		Struct as Node,
	},
};
