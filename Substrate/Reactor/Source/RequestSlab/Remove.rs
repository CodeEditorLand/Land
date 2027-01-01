//! # Reactor::RequestSlab::Remove: take a value out by key
//!
//! ## Contract
//!
//! - `remove(key) -> Option<T>` MUST remove and return the value, or `None`
//!   when `key` is stale.
//!
//! ## Limits
//!
//! - The removed key stays stale forever.

impl<T> super::RequestSlab<T> {
	/// Remove and return the value addressed by `key`.
	pub fn remove(&mut self, key: super::RequestKey) -> Option<T> {
		self.entries.remove(key)
	}
}
