//! # Graph::Structure::Cell::New: Cell::New

use super::Struct as Cell;
use crate::Graph::Structure::Port::Struct as Port;
use crate::Graph::Structure::Attribute::Struct as Attribute;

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
