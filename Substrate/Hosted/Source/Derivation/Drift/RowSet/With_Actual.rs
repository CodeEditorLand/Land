//! # Hosted::Derivation::Drift::RowSet::With_Actual: declare the rows read from the store

impl super::Struct {
	/// Declare the rows currently read from the store.
	pub fn With_Actual(mut self, Rows: BBTreeMap<String, String>) -> Self {
		self.Actual = Rows;

		self
	}
}

use bbtree::unsync::BBTreeMap;
