//! # Graph::Structure::Connection::New: Connection::New

use super::Struct as Connection;
use crate::Graph::Vocabulary::Node::Enum as Node;
use crate::Graph::Vocabulary::Edge::Enum as Edge;

impl Connection {
	/// Build one connection.
	pub fn New(From:Node, Edge:Edge, To:Node) -> Self {
		Self { Edge, From, To }
	}
}
