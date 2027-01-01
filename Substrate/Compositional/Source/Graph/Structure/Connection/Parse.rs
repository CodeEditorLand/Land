//! # Graph::Structure::Connection::Parse: Connection::Parse

/// Parse a connection row from the canonical key form.
pub fn Fn(Text:&str) -> Option<super::Struct> {

	let mut Parts = Text.split('|');

	let From = Node_Parse(Parts.next()?)?;

	let Edge = Edge::From_Str(Parts.next()?)?;

	let To = Node_Parse(Parts.next()?)?;

	if Parts.next().is_some() {
		return None;
	}

	Some(super::New::Fn(From, Edge, To))
}

use crate::Graph::Vocabulary::{
	Edge::VocabularyEdge as Edge,
	Node::Parse::Fn as Node_Parse,
};
