//! # Graph::Fold::Canonical: Canonical

/// Canonical text for a sorted graph.
pub(in crate::Graph) fn Fn(
	Nodes: &[Node],

	Connections: &[Connection],
) -> String {
	let mut Text = Hosted::Text::Builder::TextBuilderRow::New();

	for Node in Nodes {
		Text.Line(&format!("node\t{}", Node_Key(Node)));
	}

	for Connection in Connections {
		Text.Line(&format!("edge\t{}", Connection_Key(Connection)));
	}

	Text.Finish()
}

use crate::Graph::{
	Structure::Connection::{Key::Fn as Connection_Key, Struct as Connection},
	Vocabulary::Node::{Key::Fn as Node_Key, Struct as Node},
};
