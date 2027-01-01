//! # Hosted::Digest::Rows: canonical row digest
//!
//! ## Contract
//!
//! - `Fn(<Rows>) -> String`: SHA-256 over `(key, bytes)` pairs sorted by key:
//!   the canonical row digest; hashes key, NUL, bytes and newline per row.
//! - `Fn` MUST sort an index order and stream the borrowed rows without cloning
//!   the table.
//! - `Builder::New() -> Builder`: incremental canonical digest over rows
//!   already in key order (redb's table order); `Builder::Row(<Key>, <Bytes>)`
//!   adds one row and `Builder::Finish() -> String` returns the digest.
//! - `MUST` produce the same text as `super::Bytes::Fn` over the canonical
//!   material.
//!
//! ## Limits
//!
//! - Sorts by key; no canonicalisation of keys or bytes.

/// SHA-256 over `(key, bytes)` pairs sorted by key: the canonical row digest.
pub fn Fn(Rows: &[(String, Vec<u8>)]) -> String {
	let mut Order: Vec<usize> = (0..Rows.len()).collect();

	Order.sort_by(|Left, Right| Rows[*Left].0.cmp(&Rows[*Right].0));

	let mut Builder = Builder::New();

	for Index in Order {
		let (Key, Bytes) = &Rows[Index];

		Builder.Row(Key, Bytes);
	}

	Builder.Finish()
}

/// Incremental canonical digest over rows already in key order.
pub struct Builder {
	Hasher: super::Stream::DigestStream,
}

impl Builder {
	/// Start an empty canonical digest.
	pub fn New() -> Self {
		Builder { Hasher: super::Stream::DigestStream::New() }
	}

	/// Add one row: key, NUL, encoded bytes and newline.
	pub fn Row(&mut self, Key: &str, Bytes: &[u8]) {
		self.Hasher.Update(Key.as_bytes());

		self.Hasher.Update(&[0u8]);

		self.Hasher.Update(Bytes);

		self.Hasher.Update(&[b'\n']);
	}

	/// Finish and return the digest.
	pub fn Finish(self) -> String { self.Hasher.Finish() }
}

impl Default for Builder {
	fn default() -> Self { Self::New() }
}
