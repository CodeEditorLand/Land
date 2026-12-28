//! # Reactor::RequestSlab::Insert: store a value and return its key
//!
//! ## Contract
//!
//! - `insert(value) -> RequestKey` MUST store `value` and return a fresh
//!   generational key.
//!
//! ## Limits
//!
//! - A reused slot receives a newer generation, so older keys stay stale.

impl<T> super::RequestSlab<T> {

	/// Store `value` and return its generational key.
	pub fn insert(&mut self, value:T) -> super::RequestKey {
		self.entries.insert(value)
	}
}
