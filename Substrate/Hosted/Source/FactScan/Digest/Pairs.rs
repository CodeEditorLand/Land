//! # Hosted::FactScan::Digest::Pairs: digest of a key-sorted pair table
//!
//! ## Contract
//!
//! - `Fn(Table) -> String`: SHA-256 of every `(key, value)` pair in the map's
//!   key order, each written as `<key length>:<key><value length>:<value>`;
//!   each pair is fed straight into `Hosted::Digest::Stream::DigestStream` without
//!   building the concatenated material string.
//!
//! ## Limits
//!
//! - The table is already key-sorted by its map type; the length prefixes make
//!   the material unambiguous without escaping.

/// The digest of a key-sorted `(String, String)` table.
pub fn Fn(Table:&bbtree::unsync::BBTreeMap<String, String>) -> String {

	let mut Stream = crate::Digest::Stream::DigestStream::New();

	for (Key, Value) in Table {
		Stream.Update(Key.len().to_string().as_bytes());

		Stream.Update(b":");

		Stream.Update(Key.as_bytes());

		Stream.Update(Value.len().to_string().as_bytes());

		Stream.Update(b":");

		Stream.Update(Value.as_bytes());
	}

	Stream.Finish()
}
