//! # Reactor::Latest::Publish: replace the current value
//!
//! ## Contract
//!
//! - `publish(value)` MUST replace the current value, coalescing any
//!   unpublished intermediate value for each receiver.
//! - It MUST succeed when there are no receivers.
//!
//! ## Limits
//!
//! - Publishing does not wait for receivers to observe the value.

impl<T: Clone> super::Latest<T> {
	/// Replace the current value and wake receivers with the newest value.
	pub fn publish(&self, value: T) { let _ = self.sender.send_replace(value); }
}
