//! # Reactor::ByteRing::Len: count retained bytes
//!
//! ## Contract
//!
//! - `len() -> usize` MUST return the number of retained bytes.
//!
//! ## Limits
//!
//! - Never exceeds `capacity()`.

impl super::ByteRing {

	/// Return the number of retained bytes.
	pub fn len(&self) -> usize { self.bytes.len() }
}
