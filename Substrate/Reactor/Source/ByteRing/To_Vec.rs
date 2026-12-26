//! # Reactor::ByteRing::To_Vec: copy retained bytes oldest-first
//!
//! ## Contract
//!
//! - `to_vec() -> Vec<u8>` MUST return the retained bytes oldest-first.
//!
//! ## Limits
//!
//! - Copies the retained window; no view into the ring is exposed.

impl super::ByteRing {

	/// Return the retained bytes oldest-first.
	pub fn to_vec(&self) -> Vec<u8> { self.bytes.iter().copied().collect() }
}
