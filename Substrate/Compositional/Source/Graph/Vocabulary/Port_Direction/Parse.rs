//! # Graph::Vocabulary::Port_Direction::Parse: Port_Direction::Parse

impl Port_Direction {
	/// Parse the variant from its declared literal.
	pub fn Parse(Name:&str) -> Option<Self> {
		match Name {
			"in" => Some(Self::In),

			"out" => Some(Self::Out),

			"inout" => Some(Self::InOut),

			_ => None,
		}
	}
}

use super::VocabularyPort_Direction as Port_Direction;
