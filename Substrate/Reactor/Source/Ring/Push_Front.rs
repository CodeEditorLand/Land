//! # Reactor::Ring::Push_Front: prepend at the front, evicting the back when full
//!
//! ## Contract
//!
//! - `push_front(value) -> Option<T>` MUST prepend `value` and return `None`
//!   when there is room.
//! - When full, it MUST evict and return the newest (back) value and increment
//!   `dropped`.
//! - With zero capacity it MUST retain nothing, return `Some(value)` and
//!   increment `dropped`.
//!
//! ## Limits
//!
//! - Only one value is evicted per push; the caller is responsible for retrying
//!   the evicted value when it is still needed.

impl<T> super::Ring<T> {

	/// Prepend at the front, evicting and returning the back value when full.
	pub fn push_front(&mut self, value:T) -> Option<T> {
		if self.capacity == 0 {
			self.dropped += 1;

			return Some(value);
		}

		if self.entries.len() >= self.capacity {
			let evicted = self.entries.pop_back();

			self.dropped += 1;

			self.entries.push_front(value);

			evicted
		} else {
			self.entries.push_front(value);

			None
		}
	}
}
