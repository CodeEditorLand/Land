//! # Graph::Structure::Port::Parse: Port::Parse

/// Parse a port row from its canonical line.
pub fn Fn(Text:&str) -> Option<super::Struct> {

	let Parts:Vec<&str> = Text.split('\t').collect();

	match Parts.as_slice() {
		["port", Name, Direction, Kind] => {
			let Out = super::New::Fn(
				Name,

				Port_Direction::From_Str(Direction)?,

				Port_Kind::From_Str(Kind)?,
			);

			super::Check::Fn(&Out).ok()?;

			Some(Out)
		},

		_ => None,
	}
}

use crate::Graph::Vocabulary::{
	Port_Direction::VocabularyPort_Direction as Port_Direction,
	Port_Kind::VocabularyPort_Kind as Port_Kind,
};
