//! # LibraryStore::Foundation::Family::Digest_Rows
//!
//! ## Contract
//!
//! - `Fn(<Encoded>) -> String`: SHA-256 over `(key, bytes)` pairs sorted by key,
//!   hashing key, NUL, bytes and newline per row; identical to
//!   `Kernel::Identity::DigestRows` and `Derived::Digest::Rows`.
//! - `MUST` stream the borrowed rows in sorted-index order instead of cloning
//!   the whole encoded table to sort it, so a replacing write holds no second
//!   copy of the table bytes.
//!
//! ## Limits
//!
//! - Pure digest computation; no store reads or writes.

/// SHA-256 over `(key, bytes)` pairs sorted by key: the family's canonical
/// digest.
pub fn Fn(Encoded:&[(String, Vec<u8>)]) -> String {

	let mut Order:Vec<usize> = (0..Encoded.len()).collect();

	Order.sort_by(|Left, Right| Encoded[*Left].0.cmp(&Encoded[*Right].0));

	let mut Hasher = Hosted::Digest::Stream::Struct::New();

	for Index in Order {
		let (Key, Bytes) = &Encoded[Index];

		Hasher.Update(Key.as_bytes());

		Hasher.Update(&[0u8]);

		Hasher.Update(Bytes);

		Hasher.Update(&[b'\n']);
	}

	Hasher.Finish()
}
