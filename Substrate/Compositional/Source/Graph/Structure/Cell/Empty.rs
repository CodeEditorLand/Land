//! # Graph::Structure::Cell::Empty: Cell::Empty

impl Cell {
	/// Build an empty cell with only an identity.
	pub fn Empty(ID:&str) -> Self {
		Self {
			Attributes:Vec::new(),

			Bitstream:String::new(),

			Body:String::new(),

			ID:ID.to_string(),

			Ports:Vec::new(),
		}
	}
}

use super::StructureCell as Cell;
