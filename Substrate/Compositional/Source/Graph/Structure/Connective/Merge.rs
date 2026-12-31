//! # Graph::Structure::Connective::Merge: Connective::Merge

impl Connective {
	/// The union of two graphs: nodes and connections folded together.
	pub fn Merge(&self, Other:&Self) -> Result<Self, Fold_Error> {
		let mut Nodes = self.Nodes.clone();

		Nodes.extend(Other.Nodes.iter().cloned());

		let mut Connections = self.Connections.clone();

		Connections.extend(Other.Connections.iter().cloned());

		Self::Fold(Nodes, Connections)
	}
}

use super::StructureConnective as Connective;
use crate::Graph::Structure::Fold_Error::StructureFold_Error as Fold_Error;
