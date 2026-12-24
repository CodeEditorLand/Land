//! # Graph::Structure::Connection::Key: Connection::Key

use super::Struct as Connection;
use crate::Graph::Vocabulary::Edge::Enum as Edge;

impl Connection {
	/// The canonical key used for ordering and hashing.
	pub fn Key(&self) -> String {
		format!("{}|{}|{}", self.From.Key(), self.Edge.Name(), self.To.Key())
	}
}
