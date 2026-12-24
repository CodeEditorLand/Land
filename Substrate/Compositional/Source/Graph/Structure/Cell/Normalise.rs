//! # Graph::Structure::Cell::Normalise: Cell::Normalise

use super::Struct as Cell;

impl Cell {
	/// The cell with ports and attributes in canonical order.
	pub fn Normalise(&self) -> Self {
		let mut Out = self.clone();

		Out.Ports.sort();

		Out.Attributes.sort();

		Out
	}
}
