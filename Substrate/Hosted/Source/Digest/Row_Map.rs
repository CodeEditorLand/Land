//! # Hosted::Digest::Row_Map: SHA-256 of sorted row keys and value digests
//!
//! ## Contract
//!
//! - `Fn(<Rows>) -> String`: the lowercase SHA-256 hex digest of the sorted
//!   `Key` NUL `SHA256(Value)` LF rows of one key/value map.
//! - `MUST` keep the exact encoding and the sorted-key order of the map: it is
//!   the `Hosted::Derivation::Drift::RowSet::Digest` row-map identity.
//!
//! ## Limits
//!
//! - Hashes value bytes through `Hosted::Digest::Bytes`; no canonicalisation of
//!   keys or values.

use bbtree::unsync::BBTreeMap;

/// Digest one row map as sorted `Key NUL value-digest LF` rows.
pub fn Fn(Rows: &BBTreeMap<String, String>) -> String {
	let mut Stream = String::new();

	for (Key, Value) in Rows {
		Stream.push_str(Key);

		Stream.push('\0');

		Stream.push_str(&super::Bytes::Fn(Value.as_bytes()));

		Stream.push('\n');
	}

	super::Bytes::Fn(Stream.as_bytes())
}
