//! # Graph::Structure::Cell::Has_Port: Cell::Has_Port

/// Whether the cell declares a port with the given name.
pub fn Fn(Cell: &super::Struct, Name: &str) -> bool {
	Port(Cell, Name).is_some()
}

use crate::Graph::Structure::Cell::Port::Fn as Port;
