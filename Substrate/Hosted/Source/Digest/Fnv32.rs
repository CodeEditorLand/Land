//! # Hosted::Digest::Fnv32: FNV-1a 32-bit digest
//!
//! ## Contract
//!
//! - `Fn(<Bytes>) -> String`: returns the lowercase 8-character hex FNV-1a
//!   32-bit digest of `Bytes` (offset basis `0x811c9dc5`, prime `0x01000193`).
//! - `MUST` produce the same text for the same bytes on every call.
//!
//! ## Limits
//!
//! - Non-cryptographic: use `Digest::Bytes` (SHA-256) for integrity or
//!   provenance. This is the one FNV-1a 32-bit owner for frame fingerprints and
//!   other bounded previews.

/// Lowercase 8-character FNV-1a 32-bit hex digest of `Bytes`.
pub fn Fn(Bytes: &[u8]) -> String {
	let mut Hash: u32 = 0x811C9DC5;

	for Byte in Bytes {
		Hash ^= u32::from(*Byte);

		Hash = Hash.wrapping_mul(0x01000193);
	}

	format!("{Hash:08x}")
}
