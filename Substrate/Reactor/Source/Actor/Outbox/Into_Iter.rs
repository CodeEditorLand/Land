//! # Reactor::Actor::Outbox::Into_Iter: drain events in push order
//!
//! ## Contract
//!
//! - `into_iter()` MUST yield every event in push order.
//!
//! ## Limits
//!
//! - Consumes the outbox.

impl<E> super::Outbox<E> {

	/// Drain the outbox in push order.
	pub fn into_iter(self) -> std::vec::IntoIter<E> { self.events.into_iter() }
}
