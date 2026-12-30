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

	let mut Hasher = Hosted::Digest::Stream::Struct::New();

	for (Key, Bytes) in &Rows {
		Hasher.Update(Key.as_bytes());

		Hasher.Update(&[0u8]);

		Hasher.Update(Bytes);

		Hasher.Update(&[b'\n']);
	}

	Hasher.Finish()
}
