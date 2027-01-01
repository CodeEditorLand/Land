//! # Graph::Structure::Cell::Parse: Cell::Parse

/// Parse a cell row from its canonical description.
pub fn Fn(Text:&str) -> Option<super::Struct> {

	let mut Lines = Text.lines();

	let ID = Lines.next()?.strip_prefix("cell\t")?.to_string();

	let mut Ports = Vec::new();

	let mut Attributes = Vec::new();

	let mut Body = None;

	let mut Bitstream = None;

	for Line in Lines {
		let Parts:Vec<&str> = Line.split('\t').collect();

		match Parts.as_slice() {
			["port", Name, Direction, Kind] => {
				Ports.push(Port::New::Fn(
					Name,

					Port_Direction::From_Str(Direction)?,

					Port_Kind::From_Str(Kind)?,
				));
			},

			["attr", Name, Value] => {
				Attributes.push(Attribute::New::Fn(Name, Value));
			},

			["body", Value] => Body = Some(Value.to_string()),

			["bitstream", Value] => Bitstream = Some(Value.to_string()),

			_ => return None,
		}
	}

	let Out = super::New::Fn(ID, Ports, Attributes, Body?, Bitstream?);

	super::Check::Fn(&Out).ok()?;

	Some(Out)
}

use crate::Graph::{
	Structure::{Attribute, Port},
	Vocabulary::{
		Port_Direction::VocabularyPort_Direction as Port_Direction,
		Port_Kind::VocabularyPort_Kind as Port_Kind,
	},
};
