//! # Graph::Structure::Cell::Digest: Cell::Digest

impl Cell {
	/// The cell's stable digest over its canonical description.
	pub fn Digest(&self) -> Digest { Digest_Of(&self.Text()) }
}

use super::Struct as Cell;
use crate::Graph::Vocabulary::Digest::Type as Digest;
use crate::Graph::Fold::Digest_Of::Fn as Digest_Of;
