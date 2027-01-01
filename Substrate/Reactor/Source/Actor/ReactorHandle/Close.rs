//! # Reactor::Actor::ReactorHandle::Close: refuse further commands while draining
//!
//! ## Contract
//!
//! - `close()` MUST mark this handle and every clone closed so later `send` and
//!   `try_send` calls fail with `Closed(command)`.
//! - Already queued commands MUST still be handled in order; the runner ends
//!   once every handle clone is dropped and the queue is drained.
//!
//! ## Limits
//!
//! - The receiving half is not closed; `close` only refuses new sends. A `send`
//!   already waiting for capacity may still complete.

impl<C> super::ReactorHandle<C> {

	/// Mark this handle and its clones closed to further sends.
	pub fn close(&self) { self.port.close(); }
}
