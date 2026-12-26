//! # Reactor::RequestSlab::Len: count live values
//!
//! ## Contract
//!
//! - `len() -> usize` MUST return the number of live values.
//!
//! ## Limits
//!
//! - Does not count stale keys.

impl<T> super::RequestSlab<T> {

	/// Return the number of live values.
	pub fn len(&self) -> usize { self.entries.len() }
}
