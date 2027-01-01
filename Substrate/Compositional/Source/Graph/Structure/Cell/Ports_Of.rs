//! # Graph::Structure::Cell::Ports_Of: Cell::Ports_Of

/// Every port with the given direction, in canonical order.
pub fn Fn(Cell: &super::Struct, Direction: Port_Direction) -> Vec<&Port> {
	Cell.Body
		.Ports
		.iter()
		.filter(|Each| Each.Body.Direction == Direction)
		.collect()
}

use crate::Graph::{
	Structure::Port::Struct as Port,
	Vocabulary::Port_Direction::VocabularyPort_Direction as Port_Direction,
};
