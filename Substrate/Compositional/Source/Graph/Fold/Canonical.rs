//! # Graph::Fold::Canonical: Canonical

/// Canonical text for a sorted graph.
pub(in crate::Graph) fn Fn(Nodes:&[Node], Connections:&[Connection]) -> String {
	let mut Text = Hosted::Text::Builder::TextBuilderRow::New();

	for Node in Nodes {
		Text.Line(&format!("node	{}", Node.Key()));
	}

	for Connection in Connections {
		Text.Line(&format!("edge	{}", Connection.Key()));
	}

	Text.Finish()
}

use crate::Graph::{
	Fold::Canonical::Fn as Canonical,
	Structure::Connection::StructureConnection as Connection,
	Vocabulary::Node::VocabularyNode as Node,
};
