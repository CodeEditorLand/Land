//! # Graph::Structure::Cell::Ports_Of: Cell::Ports_Of

use super::Struct as Cell;
use crate::Graph::Vocabulary::Port_Direction::Enum as Port_Direction;
use crate::Graph::Structure::Port::Struct as Port;

impl Cell {
	/// Every port with the given direction, in canonical order.
	pub fn Ports_Of(&self, Direction:Port_Direction) -> Vec<&Port> {
		self.Ports.iter().filter(|Each| Each.Direction == Direction).collect()
	}
}
