//! # Graph::Structure::Connective::Parse: Connective::Parse

/// Parse canonical graph text back into a folded graph row.
pub fn Fn(Text: &str) -> Result<super::Struct, Fold_Error> {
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
				Nodes.push(
					Node::Parse::Fn(Body).ok_or_else(|| {
						Fold_Error::Malformed(Line.to_string())
					})?,
				);
			},

			"edge" => {
				Connections.push(
					Connection::Parse::Fn(Body).ok_or_else(|| {
						Fold_Error::Malformed(Line.to_string())
					})?,
				);
			},

			_ => return Err(Fold_Error::Malformed(Line.to_string())),
		}
	}

	super::Fold::Fn(Nodes, Connections)
}

use crate::Graph::{
	Structure::{Connection, Fold_Error::StructureFold_Error as Fold_Error},
	Vocabulary::Node,
};
