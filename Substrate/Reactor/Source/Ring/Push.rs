//! # Reactor::Ring::Push: append at the back, evicting the oldest when full
//!
//! ## Contract
//!
//! - `push(value) -> Option<T>` MUST append `value` at the back and return
//!   `None` when there is room.
//! - When full, it MUST evict and return the oldest value and increment
//!   `dropped`.
//! - With zero capacity it MUST retain nothing, return `Some(value)` and
//!   increment `dropped`.
//!
//! ## Limits
//!
//! - Only one value is evicted per push.

impl<T> super::Ring<T> {

	/// Append at the back, evicting and returning the oldest value when full.
	pub fn push(&mut self, value:T) -> Option<T> {
		if self.capacity == 0 {
			self.dropped += 1;

			return Some(value);
		}

		if self.entries.len() >= self.capacity {
			let evicted = self.entries.pop_front();

			self.dropped += 1;

			self.entries.push_back(value);

			evicted
		} else {
			self.entries.push_back(value);

			None
		}
	}
}
