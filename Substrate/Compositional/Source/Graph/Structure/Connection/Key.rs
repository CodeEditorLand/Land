//! # Graph::Structure::Connection::Key: Connection::Key

impl Connection {
	/// The canonical key used for ordering and hashing.
	pub fn Key(&self) -> String {
		format!("{}|{}|{}", self.From.Key(), self.Edge.Name(), self.To.Key())
	}
}

use super::StructureConnection as Connection;
use crate::Graph::Vocabulary::Edge::VocabularyEdge as Edge;
