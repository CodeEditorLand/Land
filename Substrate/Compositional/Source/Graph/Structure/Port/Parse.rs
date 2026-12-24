//! # Graph::Structure::Port::Parse: Port::Parse

use super::Struct as Port;
use crate::Graph::Vocabulary::Port_Direction::Enum as Port_Direction;
use crate::Graph::Vocabulary::Port_Kind::Enum as Port_Kind;

impl Port {
	/// Parse a port from its canonical line.
	pub fn Parse(Text:&str) -> Option<Self> {
		let Parts:Vec<&str> = Text.split('\t').collect();

		match Parts.as_slice() {
			["port", Name, Direction, Kind] => {
				let Out = Self::New(
					Name,
					Port_Direction::Parse(Direction)?,
					Port_Kind::Parse(Kind)?,
				);

				Out.Check().ok()?;

				Some(Out)
			},

			_ => None,
		}
	}
}
