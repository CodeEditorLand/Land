//! # Graph::Structure::Cell::Has_Port: Cell::Has_Port

impl Cell {
	/// Whether the cell declares a port with the given name.
	pub fn Has_Port(&self, Name:&str) -> bool { self.Port(Name).is_some() }
}

use super::StructureCell as Cell;
use crate::Graph::Structure::Port::StructurePort as Port;
