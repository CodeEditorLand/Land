//! # Hosted::Digest::Stream: incremental SHA-256 over ordered chunks
//!
//! ## Contract
//!
//! - `Struct::New() -> Struct`: an empty SHA-256 stream.
//! - `Struct::Update(<Bytes>) -> &mut Struct`: hashes the next chunk in order.
//! - `Struct::Finish() -> String`: consumes the stream and returns the
//!   lowercase SHA-256 hex digest of every chunk passed to `Update`, equal to
//!   `super::Bytes::Fn` over the concatenated bytes.
//! - `MUST` produce the same text for the same chunk sequence regardless of how
//!   the bytes were split across `Update` calls.
//!
//! ## Limits
//!
//! - SHA-256 only, unkeyed and unsalted; SHA-512 and HMAC callers keep their
//!   own hasher and pass the result through `crate::Hex::Fn`.
//! - No streaming file reader: callers open and read chunks themselves.

use sha2::Digest as _;

/// Incremental SHA-256 hasher.
pub struct Struct {

	Inner:sha2::Sha256,
}

impl Struct {

	/// An empty SHA-256 stream.
	pub fn New() -> Self { Self { Inner:sha2::Sha256::new() } }

	/// Hash the next chunk in order.
	pub fn Update(&mut self, Bytes:&[u8]) -> &mut Self {
		self.Inner.update(Bytes);

		self
	}

	/// Consume the stream and return its lowercase SHA-256 hex digest.
	pub fn Finish(self) -> String { crate::Hex::Fn(&self.Inner.finalize()) }
}

impl Default for Struct {

	fn default() -> Self { Self::New() }
}
