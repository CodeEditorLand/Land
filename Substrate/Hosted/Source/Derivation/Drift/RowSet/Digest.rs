//! # Hosted::Derivation::Drift::RowSet::Digest: digest one row map as sorted key and value-digest rows

impl super::Struct {
	/// Digest one row map as sorted `Key NUL value-digest LF` rows.
	pub fn Digest(Rows: &BBTreeMap<String, String>) -> String {
		let mut Stream = String::new();

		for (Key, Value) in Rows {
			Stream.push_str(Key);

			Stream.push('\0');

			Stream.push_str(&crate::Digest::Bytes::Fn(Value.as_bytes()));

			Stream.push('\n');
		}

		crate::Digest::Bytes::Fn(Stream.as_bytes())
	}
}

use bbtree::unsync::BBTreeMap;
