//! # Reactor::BytePort: a bounded typed port with an explicit byte budget
//!
//! ## Contract
//!
//! - `byte_bounded(capacity, max_bytes, cost)` MUST return a `BytePort<T>` and
//!   its matching `BytePortReceiver<T>`. `capacity` is the item-count bound
//!   (raised to one) and `max_bytes` is the total byte budget shared by every
//!   port clone and every queued item.
//! - `try_send(value)` MUST return `Ok(())` when both the item bound and the
//!   byte budget allow it, `Full(value)` when the item buffer is full or the
//!   remaining byte budget is smaller than `cost(&value)`, `TooLarge(value)`
//!   when the value's cost alone exceeds `max_bytes`, and `Closed(value)` when
//!   the port or channel is closed.
//! - `send(value)` MUST wait until both the item buffer and the byte budget
//!   have room, then enqueue `value`; it MUST return `Closed(value)` when the
//!   port is closed or the receiver is gone, and `TooLarge(value)` for a cost
//!   above `max_bytes`.
//! - Receiving a value through `BytePortReceiver::recv` or `try_recv` MUST
//!   release exactly `cost(&value)` bytes back to the shared budget.
//! - `close` MUST mark this port and every clone closed to further sends while
//!   queued values remain receivable; `is_closed` MUST report that mark or a
//!   closed channel.
//! - `capacity`, `max_capacity`, `remaining_bytes` and `max_bytes` MUST report
//!   the current item room, the fixed item bound, the uncommitted byte budget
//!   and the fixed byte bound.
//!
//! ## Limits
//!
//! - The byte budget is enforced with a Tokio semaphore: `max_bytes` is capped
//!   at `min(u32::MAX, Semaphore::MAX_PERMITS)` so every value cost fits one
//!   `u32` acquisition; `capacity` is capped at `Semaphore::MAX_PERMITS`.
//! - A sender reserves its value's bytes before waiting for an item slot, so
//!   bytes reserved by a blocked sender are not available to other senders
//!   until it enqueues, fails or is cancelled; dropping a `send` future returns
//!   its reservation.
//! - `close` is a port-level gate, not a receiver shutdown; use
//!   `BytePortReceiver::close` to stop accepting values and wake byte waiters.
//! - In-process only; costs are computed by the caller's closure on every send
//!   and receive, and must be deterministic for a given value.

#[path = "BytePort/Bounded.rs"]
pub mod Bounded;

#[path = "BytePort/Drop.rs"]
mod Drop_Impl;

#[path = "BytePort/Receive.rs"]
pub mod Receive;

#[path = "BytePort/Send.rs"]
pub mod Send;

#[path = "BytePort/State.rs"]
pub mod State;

#[path = "BytePort/Try_Send.rs"]
pub mod Try_Send;

use std::sync::{
	Arc,
	atomic::{AtomicBool, Ordering},
};

use tokio::sync::{Semaphore, mpsc};

pub use Bounded::byte_bounded;

/// A cloneable bounded typed port with an item bound and a byte budget.
pub struct BytePort<T> {

	/// The underlying bounded sender.
	sender: mpsc::Sender<T>,

	/// Remaining byte budget shared with the receiver and every clone.
	bytes: Arc<Semaphore>,

	/// Per-value byte cost, shared with the receiver so releases match.
	cost: Arc<dyn Fn(&T) -> usize + ::std::marker::Send + Sync + 'static>,

	/// Shared port-level closed mark.
	closed: Arc<AtomicBool>,

	/// Fixed byte budget chosen when the port was built.
	max_bytes: usize,
}

impl<T> Clone for BytePort<T> {

	fn clone(&self) -> Self {
		Self {
			sender: self.sender.clone(),

			bytes: self.bytes.clone(),

			cost: self.cost.clone(),

			closed: self.closed.clone(),

			max_bytes: self.max_bytes,
		}
	}
}

impl<T> std::fmt::Debug for BytePort<T> {

	fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		formatter
			.debug_struct("BytePort")
			.field("capacity", &self.capacity())
			.field("max_capacity", &self.max_capacity())
			.field("remaining_bytes", &self.remaining_bytes())
			.field("max_bytes", &self.max_bytes())
			.field("is_closed", &self.is_closed())
			.finish()
	}
}

/// The receiving half of a byte-budgeted port; releases bytes as it receives.
pub struct BytePortReceiver<T> {

	/// The underlying bounded receiver.
	receiver: mpsc::Receiver<T>,

	/// Byte budget shared with the port so received values release their cost.
	bytes: Arc<Semaphore>,

	/// Per-value byte cost, matching the port's closure.
	cost: Arc<dyn Fn(&T) -> usize + ::std::marker::Send + Sync + 'static>,
}

impl<T> std::fmt::Debug for BytePortReceiver<T> {

	fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		formatter
			.debug_struct("BytePortReceiver")
			.field("len", &self.len())
			.field("capacity", &self.capacity())
			.field("max_capacity", &self.max_capacity())
			.field("is_closed", &self.is_closed())
			.finish()
	}
}

/// Why a value was not enqueued by `BytePort::send`.
pub enum ByteSendError<T> {

	/// The port or its channel is closed; the value is returned.
	Closed(T),

	/// The value's cost alone exceeds the port's byte budget; it is returned.
	TooLarge(T),
}

impl<T> ByteSendError<T> {

	/// Recover the value that was not enqueued.
	pub fn into_inner(self) -> T {
		match self {
			Self::Closed(value) | Self::TooLarge(value) => value,
		}
	}

	/// Whether the port or channel was closed.
	pub fn is_closed(&self) -> bool { matches!(self, Self::Closed(_)) }

	/// Whether the value's cost exceeds the byte budget.
	pub fn is_too_large(&self) -> bool { matches!(self, Self::TooLarge(_)) }
}

impl<T> std::fmt::Debug for ByteSendError<T> {

	fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::Closed(_) => formatter.write_str("ByteSendError::Closed"),

			Self::TooLarge(_) => formatter.write_str("ByteSendError::TooLarge"),
		}
	}
}

/// Why a value was not enqueued by `BytePort::try_send`.
pub enum ByteTrySendError<T> {

	/// The item buffer is full or the remaining byte budget is too small.
	Full(T),

	/// The port or its channel is closed; the value is returned.
	Closed(T),

	/// The value's cost alone exceeds the port's byte budget; it is returned.
	TooLarge(T),
}

impl<T> ByteTrySendError<T> {

	/// Recover the value that was not enqueued.
	pub fn into_inner(self) -> T {
		match self {
			Self::Full(value) | Self::Closed(value) | Self::TooLarge(value) => {
				value
			},
		}
	}

	/// Whether the item buffer or byte budget had no room.
	pub fn is_full(&self) -> bool { matches!(self, Self::Full(_)) }

	/// Whether the port or channel was closed.
	pub fn is_closed(&self) -> bool { matches!(self, Self::Closed(_)) }

	/// Whether the value's cost exceeds the byte budget.
	pub fn is_too_large(&self) -> bool { matches!(self, Self::TooLarge(_)) }
}

impl<T> std::fmt::Debug for ByteTrySendError<T> {

	fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::Full(_) => formatter.write_str("ByteTrySendError::Full"),

			Self::Closed(_) => formatter.write_str("ByteTrySendError::Closed"),

			Self::TooLarge(_) => {
				formatter.write_str("ByteTrySendError::TooLarge")
			},
		}
	}
}
