//! # Graph::Structure::Connective::Parse: Connective::Parse

use super::Struct as Connective;
use crate::Graph::Vocabulary::Node::Enum as Node;
use crate::Graph::Structure::Connection::Struct as Connection;
use crate::Graph::Structure::Fold_Error::Enum as Fold_Error;

impl Connective {
	/// Parse canonical graph text back into a folded graph.
	pub fn Parse(Text:&str) -> Result<Self, Fold_Error> {
		let mut Nodes = Vec::new();

		let mut Connections = Vec::new();

		for Line in Text.lines() {
			if Line.is_empty() {
				continue;
			}

			let (Tag, Body) = Line
				.split_once(char::from(9))
				.ok_or_else(|| Fold_Error::Malformed(Line.to_string()))?;

			match Tag {
				"node" => {
					Nodes.push(Node::Parse(Body).ok_or_else(|| {
						Fold_Error::Malformed(Line.to_string())
					})?);
				},

				"edge" => {
					Connections.push(Connection::Parse(Body).ok_or_else(
						|| Fold_Error::Malformed(Line.to_string()),
					)?);
				},

				_ => return Err(Fold_Error::Malformed(Line.to_string())),
			}
		}

		Self::Fold(Nodes, Connections)
	}
}
