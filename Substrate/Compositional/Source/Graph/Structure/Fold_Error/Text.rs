//! # Graph::Structure::Fold_Error::Text: Fold_Error::Text

impl Fold_Error {

	/// One-line description of the fold failure.
	pub fn Text(&self) -> String {
		match self {
			Fold_Error::Unnamed(What) => format!("node has no name: {What}"),

			Fold_Error::Dangling(What) => {
				format!("connection names a missing node: {What}")
			},

			Fold_Error::Malformed(Line) => {
				format!("malformed graph line: {Line}")
			},

			Fold_Error::Cycle(Nodes) => {
				format!("graph cycle: {}", Nodes.join(" -> "))
			},
		}
	}
}

use super::StructureFold_Error as Fold_Error;
