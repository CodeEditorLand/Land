//! # Reactor::Ring::Iter: walk retained values oldest-first
//!
//! ## Contract
//!
//! - `iter()` MUST yield retained values oldest-first.
//!
//! ## Limits
//!
//! - Borrows the ring; no snapshot is made.

impl<T> super::Ring<T> {

	/// Iterate over retained values oldest-first.
	pub fn iter(&self) -> impl Iterator<Item = &T> { self.entries.iter() }
}
