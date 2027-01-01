//! # Reactor::ByteRing::Capacity: report the fixed bound
//!
//! ## Contract
//!
//! - `capacity() -> usize` MUST return the fixed bound given to `new`.
//!
//! ## Limits
//!
//! - The capacity never changes after construction.

impl super::ByteRing {

	/// Return the fixed maximum number of retained bytes.
	pub fn capacity(&self) -> usize { self.capacity }
}
