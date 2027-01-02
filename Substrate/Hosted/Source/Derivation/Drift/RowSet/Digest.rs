//! # Hosted::Derivation::Drift::RowSet::Digest: digest one row map as sorted key and value-digest rows

impl super::Struct {
	/// Digest one row map as sorted `Key NUL value-digest LF` rows.
	pub fn Digest(Rows: &BBTreeMap<String, String>) -> String {
		crate::Digest::Row_Map::Fn(Rows)
	}
}

use bbtree::unsync::BBTreeMap;
