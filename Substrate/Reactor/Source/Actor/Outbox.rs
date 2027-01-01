//! # Reactor::Actor::Outbox: events produced by one command batch
//!
//! ## Contract
//!
//! - `new()` MUST build an empty outbox.
//! - `push(event)` MUST append one event.
//! - `extend(events)` MUST append every event in iteration order.
//! - `len()` and `is_empty()` MUST report the number of collected events.
//! - `into_iter()` MUST yield events in push order.
//!
//! ## Limits
//!
//! - Owns its events; it is not shared across tasks.
//! - One outbox covers one handled batch; the runner clears it between batches.

#[path = "Outbox/Extend.rs"]
pub mod Extend;

#[path = "Outbox/Into_Iter.rs"]
pub mod Into_Iter;

#[path = "Outbox/Is_Empty.rs"]
pub mod Is_Empty;

#[path = "Outbox/Len.rs"]
pub mod Len;

#[path = "Outbox/New.rs"]
pub mod New;

#[path = "Outbox/Push.rs"]
pub mod Push;

/// Events produced while handling one batch of commands or completions.
#[derive(Debug, Clone, Default)]
pub struct Outbox<E> {
	/// Collected events in push order.
	events: Vec<E>,
}

impl<E> IntoIterator for Outbox<E> {
	type Item = E;

	type IntoIter = std::vec::IntoIter<E>;

	fn into_iter(self) -> Self::IntoIter { self.events.into_iter() }
}

impl<E> std::iter::Extend<E> for Outbox<E> {
	fn extend<I: IntoIterator<Item = E>>(&mut self, events: I) {
		self.events.extend(events);
	}
}
