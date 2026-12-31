//! # Graph::Structure::Cell::Digest: Cell::Digest

impl Cell {
	/// The cell's stable digest over its canonical description.
	pub fn Digest(&self) -> Digest { Digest_Of(&self.Text()) }
}

use super::StructureCell as Cell;
use crate::Graph::{
	Fold::Digest_Of::Fn as Digest_Of,
	Vocabulary::Digest::VocabularyDigest as Digest,
};
