//! # Graph::Structure::Port::New: Port::New

use super::Struct as Port;
use crate::Graph::Vocabulary::Port_Direction::Enum as Port_Direction;
use crate::Graph::Vocabulary::Port_Kind::Enum as Port_Kind;

impl Port {
	/// Build a typed port.
	pub fn New(Name:&str, Direction:Port_Direction, Kind:Port_Kind) -> Self {
		Self { Direction, Kind, Name:Name.to_string() }
	}
}
