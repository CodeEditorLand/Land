//! # Reactor::RequestSlab::Contains_Key: test whether a key is live
//!
//! ## Contract
//!
//! - `contains_key(key) -> bool` MUST be true exactly when `key` addresses a
//!   live value.
//!
//! ## Limits
//!
//! - Stale keys always answer false.

impl<T> super::RequestSlab<T> {
	/// Report whether `key` addresses a live value.
	pub fn contains_key(&self, key: super::RequestKey) -> bool {
		self.entries.contains_key(key)
	}
}
