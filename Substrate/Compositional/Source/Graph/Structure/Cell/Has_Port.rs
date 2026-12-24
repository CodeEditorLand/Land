//! # Graph::Structure::Cell::Has_Port: Cell::Has_Port

use super::Struct as Cell;
use crate::Graph::Structure::Port::Struct as Port;

impl Cell {
	/// Whether the cell declares a port with the given name.
	pub fn Has_Port(&self, Name:&str) -> bool { self.Port(Name).is_some() }
}
