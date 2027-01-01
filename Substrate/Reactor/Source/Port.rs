//! # Reactor::Port: a bounded typed port over a Tokio mpsc channel
//!
//! ## Contract
//!
//! - `bounded(capacity)` MUST return a `Port<T>` and its matching
//!   `tokio::sync::mpsc::Receiver<T>`.
//! - `try_send` MUST return `TrySendError::Full(value)` when the buffer is full
//!   and `TrySendError::Closed(value)` after `close` or receiver drop.
//! - `send` MUST wait for capacity and return `SendError(value)` when the port
//!   is closed.
//! - `capacity` MUST report remaining buffer capacity and `max_capacity` MUST
//!   report the fixed buffer bound.
//! - `close` MUST mark this port and every clone closed to further sends;
//!   `is_closed` MUST report that mark or a closed channel.
//!
//! ## Limits
//!
//! - A zero capacity is raised to one because a Tokio mpsc buffer must be
//!   non-empty.
//! - A capacity above Tokio's `Semaphore::MAX_PERMITS` is clamped to that
//!   maximum; `max_capacity` reports the clamped bound.
//! - `close` is a port-level gate: it does not close the receiving half, which
//!   still drains queued values and ends when every `Port` clone is dropped.

#[path = "Port/Bounded.rs"]
pub mod Bounded;

#[path = "Port/Capacity.rs"]
pub mod Capacity;

#[path = "Port/Close.rs"]
pub mod Close;

#[path = "Port/Is_Closed.rs"]
pub mod Is_Closed;

#[path = "Port/Max_Capacity.rs"]
pub mod Max_Capacity;

#[path = "Port/Send.rs"]
pub mod Send;

#[path = "Port/Try_Send.rs"]
pub mod Try_Send;

use std::sync::{Arc, atomic::AtomicBool};

pub use Bounded::bounded;

use tokio::sync::mpsc;

/// A cloneable bounded typed port.
pub struct Port<T> {

	/// The underlying bounded sender.
	sender: mpsc::Sender<T>,

	/// Shared port-level closed mark.
	closed: Arc<AtomicBool>,
}

impl<T> Clone for Port<T> {

	fn clone(&self) -> Self {
		Self { sender: self.sender.clone(), closed: self.closed.clone() }
	}
}

impl<T> std::fmt::Debug for Port<T> {

	fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		formatter
			.debug_struct("Port")
			.field("capacity", &self.capacity())
			.field("max_capacity", &self.max_capacity())
			.field("is_closed", &self.is_closed())
			.finish()
	}
}
