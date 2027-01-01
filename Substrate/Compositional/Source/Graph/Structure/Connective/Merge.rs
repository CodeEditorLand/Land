//! # Graph::Structure::Connective::Merge: Connective::Merge

/// The union of two graph rows: nodes and connections folded together.
pub fn Fn(
	Connective: &super::Struct,

	Other: &super::Struct,
) -> Result<super::Struct, Fold_Error> {
	let mut Nodes = Connective.Body.Nodes.clone();

	Nodes.extend(Other.Body.Nodes.iter().cloned());

	let mut Connections = Connective.Body.Connections.clone();

	Connections.extend(Other.Body.Connections.iter().cloned());

	super::Fold::Fn(Nodes, Connections)
}

use crate::Graph::Structure::Fold_Error::StructureFold_Error as Fold_Error;
