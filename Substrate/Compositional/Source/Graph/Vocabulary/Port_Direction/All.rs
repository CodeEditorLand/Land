//! # Graph::Vocabulary::Port_Direction::All: Port_Direction::All

impl Port_Direction {
	/// Every direction.
	pub fn All() -> [Self; 3] {
		[Port_Direction::In, Port_Direction::Out, Port_Direction::InOut]
	}
}

use super::VocabularyPort_Direction as Port_Direction;
