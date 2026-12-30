//! # Reactor::Actor::Outbox::New: build an empty outbox
//!
//! ## Contract
//!
//! - `new() -> Self` MUST build an empty outbox.
//!
//! ## Limits
//!
//! - Allocates nothing until the first event is pushed.

impl<E> super::Outbox<E> {

	/// Build an empty outbox.
	pub fn new() -> Self { Self { events:Vec::new() } }
}
