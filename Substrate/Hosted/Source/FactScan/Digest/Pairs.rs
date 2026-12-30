//! # Hosted::FactScan::Digest::Pairs: digest of a key-sorted pair table
//!
//! ## Contract
//!
//! - `Fn(Table) -> String`: SHA-256 of every `(key, value)` pair in the map's
//!   key order, each written as `<key length>:<key><value length>:<value>`.
//!
//! ## Limits
//!
//! - The table is already key-sorted by its map type; the length prefixes make
//!   the material unambiguous without escaping.

/// The digest of a key-sorted `(String, String)` table.
pub fn Fn(Table:&bbtree::unsync::BBTreeMap<String, String>) -> String {

	let mut Material = String::new();

	for (Key, Value) in Table {
		Material.push_str(&Key.len().to_string());

		Material.push(':');

		Material.push_str(Key);

		Material.push_str(&Value.len().to_string());

		Material.push(':');

		Material.push_str(Value);
	}

	crate::Digest::Bytes::Fn(Material.as_bytes())
}
