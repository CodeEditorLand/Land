//! # Graph::Structure::Connection::Parse: Connection::Parse

use super::Struct as Connection;
use crate::Graph::Vocabulary::Node::Enum as Node;
use crate::Graph::Vocabulary::Edge::Enum as Edge;

impl Connection {
	/// Parse a connection from the canonical key form.
	pub fn Parse(Text:&str) -> Option<Self> {
		let mut Parts = Text.split('|');

		let From = Node::Parse(Parts.next()?)?;

		let Edge = Edge::Parse(Parts.next()?)?;

		let To = Node::Parse(Parts.next()?)?;

		if Parts.next().is_some() {
			return None;
		}

		Some(Self::New(From, Edge, To))
	}
}
