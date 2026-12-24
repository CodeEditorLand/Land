//! # Graph::Vocabulary::Port_Direction::Name: Port_Direction::Name

use super::Enum as Port_Direction;

impl Port_Direction {
	/// The variant's declared literal.
	pub fn Name(&self) -> &'static str {
		match self {
			Self::In => "in",
			Self::Out => "out",
			Self::InOut => "inout",
		}
	}
}
