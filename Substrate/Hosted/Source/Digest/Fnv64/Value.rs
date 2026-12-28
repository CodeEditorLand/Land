//! # Hosted::Digest::Fnv64::Value: raw 64-bit FNV-1a value
//!
//! ## Contract
//!
//! - `Fn(<Bytes>) -> u64`: returns the 64-bit FNV-1a value of `Bytes` (offset
//!   basis `0xcbf29ce484222325`, prime `0x00000100000001b3`).
//! - `MUST` return the same value for the same bytes on every call.
//!
//! ## Limits
//!
//! - Non-cryptographic: numeric consumers format it themselves; prefer
//!   `Digest::Fnv64::Fn` for the canonical lowercase hex spelling.

/// Raw 64-bit FNV-1a value of `Bytes`.
pub fn Fn(Bytes:&[u8]) -> u64 {

	let mut Hash:u64 = 0xCBF29CE484222325;

	for Byte in Bytes {
		Hash ^= u64::from(*Byte);

		Hash = Hash.wrapping_mul(0x00000100000001B3);
	}

	Hash
}
