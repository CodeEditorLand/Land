//! # Graph::Structure::Cell::Parse: Cell::Parse

impl Cell {
	/// Parse a cell from its canonical description.
	pub fn Parse(Text:&str) -> Option<Self> {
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
					Ports.push(Port::New(
						Name,
						Port_Direction::Parse(Direction)?,
						Port_Kind::Parse(Kind)?,
					));
				},

				["attr", Name, Value] => {
					Attributes.push(Attribute::New(Name, Value));
				},

				["body", Value] => Body = Some(Value.to_string()),

				["bitstream", Value] => Bitstream = Some(Value.to_string()),

				_ => return None,
			}
		}

		let Out = Self::New(ID, Ports, Attributes, Body?, Bitstream?);

		Out.Check().ok()?;

		Some(Out)
	}
}

use super::StructureCell as Cell;
use crate::Graph::{
	Structure::{Attribute::StructureAttribute as Attribute, Port::StructurePort as Port},
	Vocabulary::{
		Port_Direction::VocabularyPort_Direction as Port_Direction,
		Port_Kind::VocabularyPort_Kind as Port_Kind,
	},
};
