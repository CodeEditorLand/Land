//! # Graph::Structure::Connection::Key: Connection::Key

/// The canonical key used for ordering and hashing.
pub fn Fn(Connection:&super::Struct) -> String {

	format!(
		"{}|{}|{}",

		Node::Key::Fn(&Connection.Body.From),

		Connection.Body.Edge.As_Str(),

		Node::Key::Fn(&Connection.Body.To)
	)
}

use crate::Graph::Vocabulary::{Edge::VocabularyEdge as Edge, Node};
