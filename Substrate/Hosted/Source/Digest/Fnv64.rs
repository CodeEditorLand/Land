//! # Hosted::Digest::Fnv64: FNV-1a 64-bit digest
//!
//! ## Contract
//!
//! - `Fn(<Bytes>) -> String`: returns the lowercase 16-character hex FNV-1a
//!   64-bit digest of `Bytes` (offset basis `0xcbf29ce484222325`, prime
//!   `0x00000100000001b3`).
//! - `MUST` produce the same text for the same bytes on every call.
//!
//! ## Limits
//!
//! - Non-cryptographic: use `Digest::Bytes` (SHA-256) for integrity or
//!   provenance. This is the one FNV-1a 64-bit owner for value identities and
//!   cache keys.

/// Lowercase 16-character FNV-1a 64-bit hex digest of `Bytes`.
pub fn Fn(Bytes:&[u8]) -> String {
	let mut Hash:u64 = 0xCBF29CE484222325;

	for Byte in Bytes {
		Hash ^= u64::from(*Byte);

		Hash = Hash.wrapping_mul(0x00000100000001B3);
	}

	format!("{Hash:016x}")
}
