//! # Reactor::Actor::Outbox::Len: count collected events
//!
//! ## Contract
//!
//! - `len() -> usize` MUST return the number of collected events.
//!
//! ## Limits
//!
//! - Reflects only events not yet drained.

impl<E> super::Outbox<E> {

	/// Return the number of collected events.
	pub fn len(&self) -> usize { self.events.len() }
}
