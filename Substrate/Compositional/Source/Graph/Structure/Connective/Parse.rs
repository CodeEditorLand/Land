//! # Graph::Structure::Connective::Parse: Connective::Parse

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

use super::StructureConnective as Connective;
use crate::Graph::{
	Structure::{
		Connection::StructureConnection as Connection,
		Fold_Error::StructureFold_Error as Fold_Error,
	},
	Vocabulary::Node::VocabularyNode as Node,
};
