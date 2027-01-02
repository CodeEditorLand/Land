//! # Hosted::Derivation::Drift::RowSet::With_Expected: declare the fresh expected rows

impl super::Struct {
	/// Declare the fresh expected rows.
	pub fn With_Expected(mut self, Rows: BBTreeMap<String, String>) -> Self {
		self.Expected = Rows;

		self
	}
}

use bbtree::unsync::BBTreeMap;
