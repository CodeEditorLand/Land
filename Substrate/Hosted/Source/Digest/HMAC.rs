//! # Hosted::Digest::HMAC: HMAC-SHA256 signing and verification
//!
//! ## Contract
//!
//! - `Sign(<Key>, <Bytes>) -> [u8; 32]`: returns the RFC 2104 HMAC-SHA256 tag
//!   of `Bytes` under `Key` (SHA-256 block size 64; a key longer than 64 bytes
//!   is hashed first, a shorter key is zero-padded).
//! - `Verify(<Key>, <Bytes>, <Tag>) -> bool`: true exactly when `Tag` equals
//!   `Sign(Key, Bytes)`, compared in constant time over equal-length tags;
//!   false for a length mismatch.
//! - `MUST` match the RFC 4231 test vectors and return the same tag for the
//!   same key and bytes on every call.
//!
//! ## Limits
//!
//! - HMAC-SHA256 only; unkeyed digests use `super::Bytes`, `super::Stream` or
//!   `super::SHA512`.
//! - Constant-time comparison covers equal-length tags only; a length mismatch
//!   is rejected before comparing bytes.

/// HMAC-SHA256 tag of `Bytes` under `Key`.
pub fn Sign(Key: &[u8], Bytes: &[u8]) -> [u8; 32] {
	let mut Block = [0u8; 64];

	if Key.len() > 64 {
		let Digest = Sha256::digest(Key);

		Block[..32].copy_from_slice(&Digest);
	} else {
		Block[..Key.len()].copy_from_slice(Key);
	}

	let mut Inner_Pad = [0u8; 64];

	let mut Outer_Pad = [0u8; 64];

	for Index in 0..64 {
		Inner_Pad[Index] = Block[Index] ^ 0x36;

		Outer_Pad[Index] = Block[Index] ^ 0x5C;
	}

	let mut Inner = Sha256::new();

	Inner.update(Inner_Pad);

	Inner.update(Bytes);

	let Inner_Hash = Inner.finalize();

	let mut Outer = Sha256::new();

	Outer.update(Outer_Pad);

	Outer.update(Inner_Hash);

	let mut Out = [0u8; 32];

	Out.copy_from_slice(&Outer.finalize());

	Out
}

/// Whether `Tag` is the HMAC-SHA256 tag of `Bytes` under `Key`.
pub fn Verify(Key: &[u8], Bytes: &[u8], Tag: &[u8]) -> bool {
	let Expected = Sign(Key, Bytes);

	if Tag.len() != Expected.len() {
		return false;
	}

	Expected
		.iter()
		.zip(Tag)
		.fold(0u8, |Difference, (Left, Right)| Difference | (Left ^ Right))
		== 0
}

use sha2::{Digest as _, Sha256};
