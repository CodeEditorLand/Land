//! # Graph::Structure::Port::New: Port::New

impl Port {
	/// Build a typed port.
	pub fn New(Name:&str, Direction:Port_Direction, Kind:Port_Kind) -> Self {
		Self { Direction, Kind, Name:Name.to_string() }
	}
}

use super::StructurePort as Port;
use crate::Graph::Vocabulary::{
	Port_Direction::VocabularyPort_Direction as Port_Direction,
	Port_Kind::VocabularyPort_Kind as Port_Kind,
};
