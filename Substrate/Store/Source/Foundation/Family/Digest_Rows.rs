//! # LibraryStore::Foundation::Family::Digest_Rows

use super::*;

/// SHA-256 over `(key, bytes)` pairs sorted by key: the family's canonical
/// digest.
pub fn Fn(Rows:Vec<(String, Vec<u8>)>) -> String {
	Operational::Seal::Digest_Rows::Fn(Rows)
}
