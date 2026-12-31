//! # Graph::Structure::Cell::New: Cell::New

impl Cell {
	/// Build one cell and canonicalize its ports and attributes.
	pub fn New(
		ID:String,

		mut Ports:Vec<Port>,

		mut Attributes:Vec<Attribute>,

		Body:String,

		Bitstream:String,
	) -> Self {
		Ports.sort();

		Attributes.sort();

		Self { Attributes, Bitstream, Body, ID, Ports }
	}
}

use super::StructureCell as Cell;
use crate::Graph::Structure::{
	Attribute::StructureAttribute as Attribute,
	Port::StructurePort as Port,
};
