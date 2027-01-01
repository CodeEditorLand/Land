//! # Reactor::Actor::Outbox::Extend: append many events
//!
//! ## Contract
//!
//! - `extend(events)` MUST append every event yielded by `events` in order.
//!
//! ## Limits
//!
//! - Accepts any `IntoIterator<Item = E>`.

impl<E> super::Outbox<E> {
	/// Append every event yielded by `events`.
	pub fn extend<I: IntoIterator<Item = E>>(&mut self, events: I) {
		self.events.extend(events);
	}
}
