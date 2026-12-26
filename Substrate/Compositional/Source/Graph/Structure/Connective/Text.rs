//! # Graph::Structure::Connective::Text: Connective::Text

impl Connective {

	/// The canonical graph text that the digest covers.
	pub fn Text(&self) -> String { Canonical(&self.Nodes, &self.Connections) }
}

use super::Struct as Connective;

use crate::Graph::Fold::Canonical::Fn as Canonical;
