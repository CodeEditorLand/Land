//! # Reactor::Actor::Outbox::Is_Empty: report whether no events are collected
//!
//! ## Contract
//!
//! - `is_empty() -> bool` MUST be true exactly when `len() == 0`.
//!
//! ## Limits
//!
//! - A fresh outbox is empty.

impl<E> super::Outbox<E> {

	/// Report whether the outbox holds no events.
	pub fn is_empty(&self) -> bool { self.events.is_empty() }
}
