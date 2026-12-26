//! # Reactor::Port::Is_Closed: report whether sends are refused
//!
//! ## Contract
//!
//! - `is_closed() -> bool` MUST be true after `close` on this port or any
//!   clone, or when the underlying channel has no receiver.
//!
//! ## Limits
//!
//! - A closed port may still have queued values waiting in its receiver.

impl<T> super::Port<T> {

	/// Report whether the port refuses further sends.
	pub fn is_closed(&self) -> bool {
		self.closed.load(std::sync::atomic::Ordering::Acquire)

			|| self.sender.is_closed()
	}
}
