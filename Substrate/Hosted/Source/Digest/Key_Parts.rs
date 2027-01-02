//! # Hosted::Digest::Key_Parts: SHA-256 of little-endian length-prefixed byte parts
//!
//! ## Contract
//!
//! - `Fn(<Parts>) -> String`: SHA-256 streamed over each part preceded by its
//!   little-endian 64-bit byte length, in recorded order.
//! - `MUST` keep the little-endian framing: it is the `Hosted::Derivation::Key::Of`
//!   material and is deliberately different from `Hosted::Digest::Parts`
//!   (big-endian, text-only). No derivation base key may change.
//!
//! ## Limits
//!
//! - Raw byte parts only; text callers pass `as_bytes()`. Hashing uses `sha2`;
//!   the digest is not keyed or salted.

/// Length-prefixed SHA-256 of the ordered byte parts.
pub fn Fn(Parts: &[&[u8]]) -> String {
	let mut Stream = super::Stream::DigestStream::New();

	for Part in Parts {
		Stream.Update(&(Part.len() as u64).to_le_bytes());

		Stream.Update(Part);
	}

	Stream.Finish()
}
