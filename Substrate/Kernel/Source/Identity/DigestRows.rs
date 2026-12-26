//! # Kernel::Identity::DigestRows: canonical row digest
//!
//! ## Contract
//!
//! - `Fn(<Rows>) -> Digest::Type`: SHA-256 over `(key, bytes)` pairs sorted by
//!   key: the canonical row digest; hashes key, NUL, bytes and newline per row.
//!
//! ## Limits
//!
//! - Sorts by key; no canonicalisation of keys or bytes.

/// SHA-256 over `(key, bytes)` pairs sorted by key: the canonical row digest.
pub fn Fn(mut Rows:Vec<(String, Vec<u8>)>) -> super::Digest::Type {

	Rows.sort_by(|A, B| A.0.cmp(&B.0));

	let mut Hasher = sha2::Sha256::new();

	for (Key, Bytes) in &Rows {
		Hasher.update(Key.as_bytes());

		Hasher.update([0u8]);

		Hasher.update(Bytes);

		Hasher.update([b'\n']);
	}

	let Bytes = Hasher.finalize();

	Hosted::Hex::Fn(&Bytes)
}

use sha2::Digest as _;
