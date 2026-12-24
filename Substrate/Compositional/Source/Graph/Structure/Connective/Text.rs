//! # Graph::Structure::Connective::Text: Connective::Text

use super::Struct as Connective;
use crate::Graph::Fold::Canonical::Fn as Canonical;

impl Connective {
	/// The canonical graph text that the digest covers.
	pub fn Text(&self) -> String { Canonical(&self.Nodes, &self.Connections) }
}
