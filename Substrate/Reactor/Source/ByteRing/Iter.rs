//! # Reactor::ByteRing::Iter: borrow retained bytes oldest-first
//!
//! ## Contract
//!
//! - `iter()` MUST yield retained bytes oldest-first without copying them.
//!
//! ## Limits
//!
//! - Borrows the ring; no snapshot is made. Use `to_vec()` for an owned copy.

impl super::ByteRing {

	/// Iterate over retained bytes oldest-first.
	pub fn iter(&self) -> impl Iterator<Item = &u8> { self.bytes.iter() }
}
