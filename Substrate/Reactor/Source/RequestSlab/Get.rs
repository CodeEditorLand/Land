//! # Reactor::RequestSlab::Get: borrow a value by key
//!
//! ## Contract
//!
//! - `get(key) -> Option<&T>` MUST return the live value, or `None` when `key`
//!   is stale.
//!
//! ## Limits
//!
//! - Borrows the slab for the lifetime of the returned reference.

impl<T> super::RequestSlab<T> {
	/// Borrow the value addressed by `key`.
	pub fn get(&self, key: super::RequestKey) -> Option<&T> {
		self.entries.get(key)
	}
}
