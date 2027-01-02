//! # Hosted::Derivation::Drift::Declaration::With_Rows: declare redb row sets

impl super::Struct {
	/// Declare redb row sets.
	pub fn With_Rows(mut self, Rows: Vec<RowSet>) -> Self {
		self.Rows = Rows;

		self
	}
}

use super::super::RowSet::Struct as RowSet;
