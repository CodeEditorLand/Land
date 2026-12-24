//! # Graph::Vocabulary::Port_Direction::All: Port_Direction::All

use super::Enum as Port_Direction;

impl Port_Direction {
	/// Every direction.
	pub fn All() -> [Self; 3] {
		[Port_Direction::In, Port_Direction::Out, Port_Direction::InOut]
	}
}
