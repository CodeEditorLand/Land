//! # Reactor::Actor::Outbox::Push: append one event
//!
//! ## Contract
//!
//! - `push(event)` MUST append `event` after every previously pushed event.
//!
//! ## Limits
//!
//! - Events are owned by the outbox and emitted in push order.

impl<E> super::Outbox<E> {

	/// Append one event.
	pub fn push(&mut self, event:E) { self.events.push(event); }
}
