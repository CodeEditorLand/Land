//! # Spatial::Cell::Embed::Hash: FNV-1a of a string
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> u64` MUST return the FNV-1a 64-bit hash of the string.
//!
//! ## Limits
//!
//! - FNV-1a 64-bit only.

/// FNV-1a 64-bit hash of a string: the deterministic embedding input.
pub fn Fn(Text: &str) -> u64 {
	let mut Hash = 0xCBF29CE484222325u64;

	for Byte in Text.as_bytes() {
		Hash ^= u64::from(*Byte);

		Hash = Hash.wrapping_mul(0x100000001B3);
	}

	Hash
}
