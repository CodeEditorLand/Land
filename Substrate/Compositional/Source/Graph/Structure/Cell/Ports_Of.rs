//! # Graph::Structure::Cell::Ports_Of: Cell::Ports_Of

impl Cell {
	/// Every port with the given direction, in canonical order.
	pub fn Ports_Of(&self, Direction:Port_Direction) -> Vec<&Port> {
		self.Ports.iter().filter(|Each| Each.Direction == Direction).collect()
	}
}

use super::StructureCell as Cell;
use crate::Graph::{
	Structure::Port::StructurePort as Port,
	Vocabulary::Port_Direction::VocabularyPort_Direction as Port_Direction,
};
