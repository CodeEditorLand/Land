//! # Reactor::BytePort::Bounded: build a byte-budgeted port and its receiver
//!
//! ## Contract
//!
//! - `byte_bounded(capacity, max_bytes, cost)` MUST build a bounded Tokio mpsc
//!   channel with item capacity `capacity` (raised to one and capped at
//!   `Semaphore::MAX_PERMITS`), a byte budget of `max_bytes` capped at
//!   `min(u32::MAX, Semaphore::MAX_PERMITS)`, and one shared cost closure.
//! - The returned `BytePort` and `BytePortReceiver` MUST share the same byte
//!   budget and cost closure.
//!
//! ## Limits
//!
//! - The receiver is wrapped (unlike `Port`'s raw receiver) because it must
//!   release bytes back to the budget on every receive and close the budget on
//!   drop.
//! - A zero `max_bytes` budget is preserved: only zero-cost values can be
//!   enqueued and every positive-cost value is refused as `TooLarge`.

use std::sync::{Arc, atomic::AtomicBool};

use tokio::sync::Semaphore;

use super::{BytePort, BytePortReceiver};

/// Build a byte-budgeted typed port and its matching receiver.
pub fn byte_bounded<T, F>(
	capacity:usize,

	max_bytes:usize,

	cost:F,
) -> (BytePort<T>, BytePortReceiver<T>)
where
	F: Fn(&T) -> usize + Send + Sync + 'static, {
	let capacity = capacity.clamp(1, Semaphore::MAX_PERMITS);

	let max_bytes =
		max_bytes.min(Semaphore::MAX_PERMITS).min(u32::MAX as usize);

	let (sender, receiver) = tokio::sync::mpsc::channel(capacity);

	let bytes = Arc::new(Semaphore::new(max_bytes));

	let cost:Arc<dyn Fn(&T) -> usize + Send + Sync + 'static> = Arc::new(cost);

	let closed = Arc::new(AtomicBool::new(false));

	(
		BytePort {
			sender,

			bytes:bytes.clone(),

			cost:cost.clone(),

			closed,

			max_bytes,
		},
		BytePortReceiver { receiver, bytes, cost },
	)
}
