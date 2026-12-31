//! # Graph::Structure::Connection::Parse: Connection::Parse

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

use super::StructureConnection as Connection;
use crate::Graph::Vocabulary::{Edge::VocabularyEdge as Edge, Node::VocabularyNode as Node};
