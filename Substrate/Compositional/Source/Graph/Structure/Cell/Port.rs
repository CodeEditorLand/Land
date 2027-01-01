//! # Graph::Structure::Cell::Port: Cell::Port

/// The cell's port by name, if present.
pub fn Fn<'a>(Cell: &'a super::Struct, Name: &str) -> Option<&'a Port> {
	Cell.Body.Ports.iter().find(|Each| Each.Body.Name == Name)
}

use crate::Graph::Structure::Port::Struct as Port;
