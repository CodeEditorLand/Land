//! # Reactor::ByteRing::New: build a bounded byte ring
//!
//! ## Contract
//!
//! - `new(capacity) -> Self` MUST build an empty byte ring bounded to
//!   `capacity`.
//!
//! ## Limits
//!
//! - A zero capacity is preserved; the ring then retains nothing.

impl super::ByteRing {
	/// Build an empty byte ring bounded to `capacity`.
	pub fn new(capacity: usize) -> Self {
		Self {
			capacity,

			bytes: std::collections::VecDeque::with_capacity(capacity),

			dropped: 0,
		}
	}
}
