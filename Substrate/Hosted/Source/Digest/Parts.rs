//! # Hosted::Digest::Parts: SHA-256 of length-prefixed text parts
//!
//! ## Contract
//!
//! - `Fn(<Parts>) -> String`: the lowercase SHA-256 hex digest of the exact
//!   material `land.stage-parts/1\0` followed by one big-endian 64-bit byte
//!   length and the UTF-8 bytes of each part in recorded order.
//! - `MUST` keep the exact `land.stage-parts/1\0` big-endian framing: it is the
//!   one ordered composite identity behind stage keys, verification outcome
//!   digests, certificate verification identities and Merkle leaf/node
//!   material.
//! - `MUST` be order-sensitive: the same parts in another order produce a
//!   different digest.
//!
//! ## Limits
//!
//! - Text parts only; binary material enters through its canonical hex or
//!   text spelling. Hashing uses `sha2`; the digest is not keyed or salted.

/// SHA-256 of an ordered list of length-prefixed text parts.
pub fn Fn(Parts: &[&str]) -> String {
	let mut Material = Vec::new();

	Material.extend_from_slice(b"land.stage-parts/1\0");

	for Part in Parts {
		Material.extend_from_slice(&(Part.len() as u64).to_be_bytes());

		Material.extend_from_slice(Part.as_bytes());
	}

	super::Bytes::Fn(&Material)
}
