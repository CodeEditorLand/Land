//! # LibraryStore::Derived::Digest: the canonical derived-row digest and its algorithm tag
//!
//! ## Contract
//!
//! - `Rows` MUST compute SHA-256 over the sorted `(key, encoded row)` pairs,
//!   hashing key, NUL, bytes and newline per row (`Operational::Seal::
//!   Digest_Rows`).
//! - `Builder` MUST compute the same digest incrementally over rows already in
//!   key order (redb's table order), so a reader or verifier never has to copy
//!   every row into a second buffer.
//! - `Algorithm` MUST be the tag written as `DigestAlgorithm` in derived
//!   metadata; a reader MUST accept a metadata row without the tag (legacy) and
//!   MUST refuse an unknown tag.
//!
//! ## Limits
//!
//! - Pure digest computation; metadata writing and verification live in
//!   `Derived::Publish` and `Derived::Read`.

/// The digest algorithm tag written to derived metadata.
pub const Algorithm:&str = "Land.Derived.Digest/1";

/// The canonical digest over encoded `(key, bytes)` rows.
pub fn Rows(Encoded:&[(String, Vec<u8>)]) -> String {

	let mut Order:Vec<usize> = (0..Encoded.len()).collect();

	Order.sort_by(|A, B| Encoded[*A].0.cmp(&Encoded[*B].0));

	let mut Builder = Builder::New();

	for Index in Order {
		Builder.Row(&Encoded[Index].0, &Encoded[Index].1);
	}

	Builder.Finish()
}

/// Incremental canonical digest over rows already in key order.
pub struct Builder {

	Hasher:Hosted::Digest::Stream::Struct,
}

impl Builder {

	/// Start an empty canonical digest.
	pub fn New() -> Self {
		Builder { Hasher:Hosted::Digest::Stream::Struct::New() }
	}

	/// Add one row: key, NUL, encoded bytes and newline.
	pub fn Row(&mut self, Key:&str, Bytes:&[u8]) {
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
