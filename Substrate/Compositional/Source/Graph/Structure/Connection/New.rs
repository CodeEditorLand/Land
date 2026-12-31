//! # Graph::Structure::Connection::New: Connection::New

impl Connection {
	/// Build one connection.
	pub fn New(From:Node, Edge:Edge, To:Node) -> Self {
		Self { Edge, From, To }
	}
}

use super::StructureConnection as Connection;
use crate::Graph::Vocabulary::{Edge::VocabularyEdge as Edge, Node::VocabularyNode as Node};
