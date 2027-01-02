//! # Hosted::Derivation::Drift::RowSet::New: start one empty row set declaration

impl super::Struct {
	/// Start one empty row set declaration.
	pub fn New(Table: &str) -> Self {
		Self {
			Table: Table.to_string(),
			Expected: BBTreeMap::new(),
			Actual: BBTreeMap::new(),
		}
	}
}

use bbtree::unsync::BBTreeMap;
