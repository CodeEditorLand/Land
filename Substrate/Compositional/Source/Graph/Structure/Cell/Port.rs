//! # Graph::Structure::Cell::Port: Cell::Port

impl Cell {

	/// The cell's port by name, if present.
	pub fn Port(&self, Name:&str) -> Option<&Port> {
		self.Ports.iter().find(|Each| Each.Name == Name)
	}
}

use super::Struct as Cell;

use crate::Graph::Structure::Port::Struct as Port;
