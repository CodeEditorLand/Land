//! # Reactor::Actor::ReactorHandle::Is_Closed: report whether commands are refused
//!
//! ## Contract
//!
//! - `is_closed() -> bool` MUST be true when the reactor's command port is
//!   closed.
//!
//! ## Limits
//!
//! - A closed handle may still have queued commands being drained.

impl<C> super::ReactorHandle<C> {

	/// Report whether the reactor's command port is closed.
	pub fn is_closed(&self) -> bool { self.port.is_closed() }
}
