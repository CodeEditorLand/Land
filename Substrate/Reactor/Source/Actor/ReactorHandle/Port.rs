//! # Reactor::Actor::ReactorHandle::Port: borrow the bounded port behind a handle
//!
//! ## Contract
//!
//! - `port()` MUST return the bounded port shared by every clone of this
//!   handle.
//!
//! ## Limits
//!
//! - A crate-internal composition hook used by `Operation::Operations` to route
//!   completions into a spawned proactor; it is not public surface and adds no
//!   behaviour to the handle.

impl<C> super::ReactorHandle<C> {

	/// Borrow the bounded port behind this handle for in-crate composition.
	pub(crate) fn port(&self) -> &crate::Port<C> { &self.port }
}
