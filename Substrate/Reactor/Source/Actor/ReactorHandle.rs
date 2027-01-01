//! # Reactor::Actor::ReactorHandle: a cloneable typed command handle
//!
//! ## Contract
//!
//! - `send(command)` MUST wait for capacity and enqueue the command.
//! - `try_send(command)` MUST enqueue without waiting or refuse when full.
//! - `is_closed()` MUST report whether the reactor's command port is closed.
//! - `close()` MUST refuse further sends from this handle and every clone while
//!   already queued commands continue to drain.
//!
//! ## Limits
//!
//! - Cloning shares the same bounded port; the reactor task stops once every
//!   handle clone is dropped and the queued commands are drained.

#[path = "ReactorHandle/Close.rs"]
pub mod Close;

#[path = "ReactorHandle/Is_Closed.rs"]
pub mod Is_Closed;

#[path = "ReactorHandle/Port.rs"]
mod Port_Impl;

#[path = "ReactorHandle/Send.rs"]
pub mod Send;

#[path = "ReactorHandle/Try_Send.rs"]
pub mod Try_Send;

/// A cloneable typed command handle to a spawned reactor.
pub struct ReactorHandle<C> {
	/// The bounded command port.
	pub(super) port: crate::Port<C>,
}

impl<C> Clone for ReactorHandle<C> {
	fn clone(&self) -> Self { Self { port: self.port.clone() } }
}

impl<C> std::fmt::Debug for ReactorHandle<C> {
	fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		formatter.debug_tuple("ReactorHandle").field(&self.port).finish()
	}
}
